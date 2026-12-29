import java.io.PrintWriter;
import java.lang.classfile.ClassFile;
import java.lang.classfile.ClassTransform;
import java.lang.classfile.CodeBuilder;
import java.lang.classfile.CodeElement;
import java.lang.classfile.CodeTransform;
import java.lang.constant.ClassDesc;
import java.lang.constant.ConstantDescs;
import java.lang.constant.MethodTypeDesc;
import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.ProtectionDomain;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;

import net.minecraft.commands.arguments.blocks.BlockStateParser;
import net.minecraft.core.BlockPos;
import net.minecraft.core.HolderSet;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.status.ChunkStatus;

/**
 * A Java agent that records chunks of the vanilla server, decorated in the order in which an
 * instance decorates for one request: in tiles of 2 by 2 (src/provider/serve.rs). Run it with
 * record-chunks.sh.
 *
 * <p>Argument: {@code output,dimension,seed,x,z,side}. In place of {@code x} there may be the ID of
 * a structure; the wanted chunks are then around the one of it nearest to the origin, and {@code z}
 * does not count. On the first server tick it takes each
 * chunk of the 3 by 3 around the wanted ones to the status {@code features}, one at a time, then
 * post-processes the wanted chunks as vanilla does before a player sees them, writes every block
 * of them and stops the server.
 */
public final class ChunkRecorder {
    private static String[] request;

    private ChunkRecorder() {}

    public static void premain(String argument, Instrumentation instrumentation) {
        request = argument.split(",");
        instrumentation.addTransformer(new ClassFileTransformer() {
            @Override
            public byte[] transform(ClassLoader loader, String name, Class<?> redefined,
                    ProtectionDomain domain, byte[] bytes) {
                return "net/minecraft/server/MinecraftServer".equals(name) ? hook(bytes) : null;
            }
        });
    }

    private static byte[] hook(byte[] bytes) {
        CodeTransform atStart = new CodeTransform() {
            @Override
            public void atStart(CodeBuilder code) {
                code.aload(0).invokestatic(ClassDesc.of("ChunkRecorder"), "tick",
                        MethodTypeDesc.of(ConstantDescs.CD_void, ConstantDescs.CD_Object));
            }

            @Override
            public void accept(CodeBuilder code, CodeElement element) {
                code.with(element);
            }
        };
        ClassFile classFile = ClassFile.of();
        return classFile.transformClass(classFile.parse(bytes),
                ClassTransform.transformingMethodBodies(
                        method -> method.methodName().equalsString("tickServer"), atStart));
    }

    /** Called at the start of each server tick. */
    public static void tick(Object instance) {
        if (request == null) {
            return;
        }
        String[] asked = request;
        request = null;
        MinecraftServer server = (MinecraftServer) instance;
        // Without a request this is the run that only makes the world.
        if (asked.length > 1) {
            try {
                Recording.record(server, asked);
                System.out.println("CHUNKS RECORDED");
            } catch (Throwable e) {
                e.printStackTrace();
            }
        }
        server.halt(false);
    }
}

/**
 * What uses the server's classes. It is a class of its own so that the agent above loads none of
 * them before its transformer is in place.
 */
final class Recording {
    private Recording() {}

    static void record(MinecraftServer server, String[] asked) throws Exception {
        ServerLevel level = server.getLevel(switch (asked[1]) {
            case "nether" -> Level.NETHER;
            case "end" -> Level.END;
            default -> Level.OVERWORLD;
        });
        int side = Integer.parseInt(asked[5]);
        ChunkPos corner = asked[3].contains(":")
                ? around(level, asked[3], side)
                : new ChunkPos(Integer.parseInt(asked[3]), Integer.parseInt(asked[4]));
        int x = corner.x();
        int z = corner.z();
        List<ChunkPos> wanted = new ArrayList<>();
        for (int dx = 0; dx < side; dx++) {
            for (int dz = 0; dz < side; dz++) {
                wanted.add(new ChunkPos(x + dx, z + dz));
            }
        }
        for (ChunkPos pos : order(wanted)) {
            if (level.getChunkSource().getChunk(pos.x(), pos.z(), ChunkStatus.FEATURES, false) != null) {
                throw new IllegalStateException("vanilla had decorated " + pos + " out of order");
            }
            level.getChunkSource().getChunk(pos.x(), pos.z(), ChunkStatus.FEATURES, true);
        }
        // A chunk is post-processed once it and the chunks around it are full.
        for (ChunkPos pos : wanted) {
            for (int dx = -1; dx <= 1; dx++) {
                for (int dz = -1; dz <= 1; dz++) {
                    level.getChunk(pos.x() + dx, pos.z() + dz);
                }
            }
        }
        for (ChunkPos pos : wanted) {
            level.getChunk(pos.x(), pos.z()).postProcessGeneration(level);
        }
        try (PrintWriter out = new PrintWriter(Files.newBufferedWriter(Path.of(asked[0])))) {
            out.println("# Vanilla 26.4.1, recorded by reference/record-chunks.sh.");
            out.println("# Do not edit: record again.");
            out.println("seed " + asked[2]);
            for (ChunkPos pos : wanted) {
                write(out, level.getChunk(pos.x(), pos.z()), level.getMinY(), level.getHeight());
            }
        }
    }

    /** The north-west corner of the square of chunks around the nearest {@code id}. */
    private static ChunkPos around(ServerLevel level, String id, int side) {
        var structure = level.registryAccess().lookupOrThrow(Registries.STRUCTURE)
                .getOrThrow(ResourceKey.create(Registries.STRUCTURE, Identifier.parse(id)));
        var found = level.getChunkSource().getGenerator().findNearestMapStructure(
                level, HolderSet.direct(structure), BlockPos.ZERO, 100, false);
        if (found == null) {
            throw new IllegalStateException("no " + id + " near the origin");
        }
        BlockPos at = found.getFirst();
        return new ChunkPos((at.getX() >> 4) - side / 2, (at.getZ() >> 4) - side / 2);
    }

    /**
     * The 3 by 3 chunks around each wanted one, in tiles of 2 by 2 from their north-west corner:
     * first the tiles of even columns and rows, then those of odd rows, of odd columns, and of
     * both. In a tile the chunks go x then z.
     */
    private static List<ChunkPos> order(List<ChunkPos> wanted) {
        Set<ChunkPos> around = new HashSet<>();
        for (ChunkPos pos : wanted) {
            for (int dx = -1; dx <= 1; dx++) {
                for (int dz = -1; dz <= 1; dz++) {
                    around.add(new ChunkPos(pos.x() + dx, pos.z() + dz));
                }
            }
        }
        int west = around.stream().mapToInt(ChunkPos::x).min().orElseThrow();
        int north = around.stream().mapToInt(ChunkPos::z).min().orElseThrow();
        List<ChunkPos> out = new ArrayList<>(around);
        out.sort(Comparator.<ChunkPos>comparingInt(pos -> (pos.x() - west) / 2 % 2)
                .thenComparingInt(pos -> (pos.z() - north) / 2 % 2)
                .thenComparingInt(pos -> (pos.x() - west) / 2)
                .thenComparingInt(pos -> (pos.z() - north) / 2)
                .thenComparingInt(ChunkPos::x)
                .thenComparingInt(ChunkPos::z));
        return out;
    }

    /** One chunk: its block states, then runs "count*state" in y, z, x order. */
    private static void write(PrintWriter out, ChunkAccess chunk, int minY, int height) {
        Map<BlockState, Integer> states = new LinkedHashMap<>();
        StringBuilder runs = new StringBuilder("runs");
        BlockPos.MutableBlockPos at = new BlockPos.MutableBlockPos();
        int last = -1;
        int run = 0;
        for (int i = 0; i < height * 256; i++) {
            at.set(chunk.getPos().getMinBlockX() + i % 16, minY + i / 256,
                    chunk.getPos().getMinBlockZ() + i / 16 % 16);
            // Not chunk.getBlockState: it answers air for a section that holds only air blocks,
            // where the chunk that vanilla saves and sends to players keeps its cave air.
            BlockState state = chunk.getSection(chunk.getSectionIndex(at.getY()))
                    .getBlockState(i % 16, at.getY() & 15, i / 16 % 16);
            int id = states.computeIfAbsent(state, s -> states.size());
            if (id != last && run > 0) {
                runs.append(' ').append(run).append('*').append(last);
                run = 0;
            }
            last = id;
            run++;
        }
        runs.append(' ').append(run).append('*').append(last);
        out.println("chunk " + chunk.getPos().x() + " " + chunk.getPos().z() + " " + minY);
        states.keySet().forEach(state -> out.println("state " + BlockStateParser.serialize(state)));
        out.println(runs);
    }
}
