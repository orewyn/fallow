//! The `data modify storage` lines.

/// Adds the lines that change a command storage to the list, and hands it to the next macro.
macro_rules! storage_modify {
    ($next:ident $($rest:ident)* ; $($lines:tt)*) => {
        $next! { $($rest)* ; $($lines)*
            storage_value
                "data modify storage <id:id> <path:nbt_path> <op:append|prepend|set|merge> value <new:nbt_tag>"
                (ctx cmd, id: &str, path: &str, op: &str, new: &str)
                => Args::storage(id).modify(path, edit(op), value(ctx, new)?)?;
            storage_block
                "data modify storage <id:id> <path:nbt_path> <op:append|prepend|set|merge> <how:from|string> \
                 block <source:block_pos> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, id: &str, path: &str, op: &str, how: &str, source: BlockPos,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::storage(id).modify(path, edit(op),
                    from(how, Args::block(ctx, cmd, source)?, source_path, start, end)?)?;
            storage_entity
                "data modify storage <id:id> <path:nbt_path> <op:append|prepend|set|merge> <how:from|string> \
                 entity <source:entity> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, id: &str, path: &str, op: &str, how: &str, source: Entity,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::storage(id).modify(path, edit(op),
                    from(how, Args::entity(source), source_path, start, end)?)?;
            storage_storage
                "data modify storage <id:id> <path:nbt_path> <op:append|prepend|set|merge> <how:from|string> \
                 storage <source:id> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, id: &str, path: &str, op: &str, how: &str, source: &str,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::storage(id).modify(path, edit(op),
                    from(how, Args::storage(source), source_path, start, end)?)?;
            storage_insert_value
                "data modify storage <id:id> <path:nbt_path> insert <index:int> value <new:nbt_tag>"
                (ctx cmd, id: &str, path: &str, index: i32, new: &str)
                => Args::storage(id).modify(path, DataEdit::Insert(index), value(ctx, new)?)?;
            storage_insert_block
                "data modify storage <id:id> <path:nbt_path> insert <index:int> <how:from|string> \
                 block <source:block_pos> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, id: &str, path: &str, index: i32, how: &str, source: BlockPos,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::storage(id).modify(path, DataEdit::Insert(index),
                    from(how, Args::block(ctx, cmd, source)?, source_path, start, end)?)?;
            storage_insert_entity
                "data modify storage <id:id> <path:nbt_path> insert <index:int> <how:from|string> \
                 entity <source:entity> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, id: &str, path: &str, index: i32, how: &str, source: Entity,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::storage(id).modify(path, DataEdit::Insert(index),
                    from(how, Args::entity(source), source_path, start, end)?)?;
            storage_insert_storage
                "data modify storage <id:id> <path:nbt_path> insert <index:int> <how:from|string> \
                 storage <source:id> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, id: &str, path: &str, index: i32, how: &str, source: &str,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::storage(id).modify(path, DataEdit::Insert(index),
                    from(how, Args::storage(source), source_path, start, end)?)?;
        }
    };
}
