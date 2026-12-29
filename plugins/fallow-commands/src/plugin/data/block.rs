//! The `data modify block` lines.

/// Adds the lines that change a block entity to the list, and hands it to the next macro.
macro_rules! block_modify {
    ($next:ident $($rest:ident)* ; $($lines:tt)*) => {
        $next! { $($rest)* ; $($lines)*
            block_value
                "data modify block <pos:block_pos> <path:nbt_path> <op:append|prepend|set|merge> value <new:nbt_tag>"
                (ctx cmd, pos: BlockPos, path: &str, op: &str, new: &str)
                => Args::block(ctx, cmd, pos)?.modify(path, edit(op), value(ctx, new)?)?;
            block_block
                "data modify block <pos:block_pos> <path:nbt_path> <op:append|prepend|set|merge> <how:from|string> \
                 block <source:block_pos> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, pos: BlockPos, path: &str, op: &str, how: &str, source: BlockPos,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::block(ctx, cmd, pos)?.modify(path, edit(op),
                    from(how, Args::block(ctx, cmd, source)?, source_path, start, end)?)?;
            block_entity
                "data modify block <pos:block_pos> <path:nbt_path> <op:append|prepend|set|merge> <how:from|string> \
                 entity <source:entity> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, pos: BlockPos, path: &str, op: &str, how: &str, source: Entity,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::block(ctx, cmd, pos)?.modify(path, edit(op),
                    from(how, Args::entity(source), source_path, start, end)?)?;
            block_storage
                "data modify block <pos:block_pos> <path:nbt_path> <op:append|prepend|set|merge> <how:from|string> \
                 storage <source:id> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, pos: BlockPos, path: &str, op: &str, how: &str, source: &str,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::block(ctx, cmd, pos)?.modify(path, edit(op),
                    from(how, Args::storage(source), source_path, start, end)?)?;
            block_insert_value
                "data modify block <pos:block_pos> <path:nbt_path> insert <index:int> value <new:nbt_tag>"
                (ctx cmd, pos: BlockPos, path: &str, index: i32, new: &str)
                => Args::block(ctx, cmd, pos)?.modify(path, DataEdit::Insert(index), value(ctx, new)?)?;
            block_insert_block
                "data modify block <pos:block_pos> <path:nbt_path> insert <index:int> <how:from|string> \
                 block <source:block_pos> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, pos: BlockPos, path: &str, index: i32, how: &str, source: BlockPos,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::block(ctx, cmd, pos)?.modify(path, DataEdit::Insert(index),
                    from(how, Args::block(ctx, cmd, source)?, source_path, start, end)?)?;
            block_insert_entity
                "data modify block <pos:block_pos> <path:nbt_path> insert <index:int> <how:from|string> \
                 entity <source:entity> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, pos: BlockPos, path: &str, index: i32, how: &str, source: Entity,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::block(ctx, cmd, pos)?.modify(path, DataEdit::Insert(index),
                    from(how, Args::entity(source), source_path, start, end)?)?;
            block_insert_storage
                "data modify block <pos:block_pos> <path:nbt_path> insert <index:int> <how:from|string> \
                 storage <source:id> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, pos: BlockPos, path: &str, index: i32, how: &str, source: &str,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::block(ctx, cmd, pos)?.modify(path, DataEdit::Insert(index),
                    from(how, Args::storage(source), source_path, start, end)?)?;
        }
    };
}
