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
import java.util.Arrays;
import java.util.Comparator;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.regex.Pattern;

import net.minecraft.commands.arguments.blocks.BlockStateParser;
import net.minecraft.core.BlockPos;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.status.ChunkStatus;

/**
 * A Java agent that records chunks of the vanilla server, decorated in the order in which
 * fallow:world-gen serves them (src/provider/order.rs). Run it with record-chunks.sh.
 *
 * <p>Argument: {@code order.rs,output,dimension,seed,x,z,side}. On the first server tick it takes
 * each chunk that the wanted ones depend on to the status {@code features}, one at a time, then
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
        ServerLevel level = server.getLevel(switch (asked[2]) {
            case "nether" -> Level.NETHER;
            case "end" -> Level.END;
            default -> Level.OVERWORLD;
        });
        int x = Integer.parseInt(asked[4]);
        int z = Integer.parseInt(asked[5]);
        int side = Integer.parseInt(asked[6]);
        List<ChunkPos> wanted = new ArrayList<>();
        for (int dx = 0; dx < side; dx++) {
            for (int dz = 0; dz < side; dz++) {
                wanted.add(new ChunkPos(x + dx, z + dz));
            }
        }
        int[] turns = turns(Path.of(asked[0]));
        for (ChunkPos pos : order(turns, wanted)) {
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
        try (PrintWriter out = new PrintWriter(Files.newBufferedWriter(Path.of(asked[1])))) {
            out.println("# Vanilla 26.4.1, recorded by reference/record-chunks.sh.");
            out.println("# Do not edit: record again.");
            out.println("seed " + asked[3]);
            out.println("turns " + Arrays.toString(turns).replaceAll("[\\[\\] ]", ""));
            for (ChunkPos pos : wanted) {
                write(out, level.getChunk(pos.x(), pos.z()), level.getMinY(), level.getHeight());
            }
        }
    }

    /** The TURNS table of order.rs: the turn of each colour. */
    private static int[] turns(Path source) throws Exception {
        var table = Pattern.compile("TURNS: \\[u8; \\d+] = \\[([^\\]]+)]").matcher(Files.readString(source));
        if (!table.find()) {
            throw new IllegalStateException("no TURNS table in " + source);
        }
        return Arrays.stream(table.group(1).split(",")).map(String::trim).filter(t -> !t.isEmpty())
                .mapToInt(Integer::parseInt).toArray();
    }

    private static int turn(int[] turns, ChunkPos pos) {
        int period = (int) Math.sqrt(turns.length);
        return turns[Math.floorMod(pos.x(), period) * period + Math.floorMod(pos.z(), period)];
    }

    /** Every chunk that the wanted ones depend on, by turn, as order.rs has it. */
    private static List<ChunkPos> order(int[] turns, List<ChunkPos> wanted) {
        List<ChunkPos> open = new ArrayList<>();
        for (ChunkPos pos : wanted) {
            open.addAll(square(pos, 1));
        }
        Set<ChunkPos> seen = new LinkedHashSet<>();
        while (!open.isEmpty()) {
            ChunkPos next = open.removeLast();
            if (seen.add(next)) {
                square(next, 2).stream().filter(p -> turn(turns, p) < turn(turns, next)).forEach(open::add);
            }
        }
        return seen.stream().sorted(Comparator.<ChunkPos>comparingInt(p -> turn(turns, p))
                .thenComparingInt(ChunkPos::x).thenComparingInt(ChunkPos::z)).toList();
    }

    private static List<ChunkPos> square(ChunkPos pos, int radius) {
        List<ChunkPos> out = new ArrayList<>();
        for (int dx = -radius; dx <= radius; dx++) {
            for (int dz = -radius; dz <= radius; dz++) {
                out.add(new ChunkPos(pos.x() + dx, pos.z() + dz));
            }
        }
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
            int id = states.computeIfAbsent(chunk.getBlockState(at), s -> states.size());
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
