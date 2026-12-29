//! The `data modify entity` lines.

/// Adds the lines that change an entity to the list, and hands it to the next macro.
macro_rules! entity_modify {
    ($next:ident $($rest:ident)* ; $($lines:tt)*) => {
        $next! { $($rest)* ; $($lines)*
            entity_value
                "data modify entity <target:entity> <path:nbt_path> <op:append|prepend|set|merge> value <new:nbt_tag>"
                (ctx cmd, target: Entity, path: &str, op: &str, new: &str)
                => Args::entity(target).modify(path, edit(op), value(ctx, new)?)?;
            entity_block
                "data modify entity <target:entity> <path:nbt_path> <op:append|prepend|set|merge> <how:from|string> \
                 block <source:block_pos> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, target: Entity, path: &str, op: &str, how: &str, source: BlockPos,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::entity(target).modify(path, edit(op),
                    from(how, Args::block(ctx, cmd, source)?, source_path, start, end)?)?;
            entity_entity
                "data modify entity <target:entity> <path:nbt_path> <op:append|prepend|set|merge> <how:from|string> \
                 entity <source:entity> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, target: Entity, path: &str, op: &str, how: &str, source: Entity,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::entity(target).modify(path, edit(op),
                    from(how, Args::entity(source), source_path, start, end)?)?;
            entity_storage
                "data modify entity <target:entity> <path:nbt_path> <op:append|prepend|set|merge> <how:from|string> \
                 storage <source:id> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, target: Entity, path: &str, op: &str, how: &str, source: &str,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::entity(target).modify(path, edit(op),
                    from(how, Args::storage(source), source_path, start, end)?)?;
            entity_insert_value
                "data modify entity <target:entity> <path:nbt_path> insert <index:int> value <new:nbt_tag>"
                (ctx cmd, target: Entity, path: &str, index: i32, new: &str)
                => Args::entity(target).modify(path, DataEdit::Insert(index), value(ctx, new)?)?;
            entity_insert_block
                "data modify entity <target:entity> <path:nbt_path> insert <index:int> <how:from|string> \
                 block <source:block_pos> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, target: Entity, path: &str, index: i32, how: &str, source: BlockPos,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::entity(target).modify(path, DataEdit::Insert(index),
                    from(how, Args::block(ctx, cmd, source)?, source_path, start, end)?)?;
            entity_insert_entity
                "data modify entity <target:entity> <path:nbt_path> insert <index:int> <how:from|string> \
                 entity <source:entity> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, target: Entity, path: &str, index: i32, how: &str, source: Entity,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::entity(target).modify(path, DataEdit::Insert(index),
                    from(how, Args::entity(source), source_path, start, end)?)?;
            entity_insert_storage
                "data modify entity <target:entity> <path:nbt_path> insert <index:int> <how:from|string> \
                 storage <source:id> [source_path:nbt_path] [start:int] [end:int]"
                (ctx cmd, target: Entity, path: &str, index: i32, how: &str, source: &str,
                 source_path: Option<&str>, start: Option<i64>, end: Option<i64>)
                => Args::entity(target).modify(path, DataEdit::Insert(index),
                    from(how, Args::storage(source), source_path, start, end)?)?;
        }
    };
}
