# fallow-tags

Reads the tag files of vanilla's data and says what a tag holds, also through the tags that it names. `fallow-crafting` and `fallow-commands` use it.

Give each file to `Tags::add` under its name with the `#`. `Tags::missing` names a tag that has no file yet, so read that one next.

The first question after a tag changes makes one index of the tags that hold each name. To ask many questions about one name, take `Tags::holding` once and ask it.

A file of vanilla's data does not have what a data pack adds. For a tag of blocks or items, give `Tags::insert` the members that the instance names (`Ctx::block_tag`, `Ctx::item_tag`), or ask it with `Names::holds_as` and `Ctx::item_tagged`.
