//! The switches of the mobs: a plugin for each, which the config turns on.

/// The plugins that turn one mob on, each with its struct.
macro_rules! switches {
    ($($name:ident = $id:literal),* $(,)?) => {$(
        /// A switch of one mob.
        #[orewyn::plugin(id = $id)]
        #[derive(Default)]
        pub(crate) struct $name;

        #[orewyn::handlers(id = $id)]
        impl $name {}
    )*};
}

switches!(
    Armadillo = "fallow:mobs/armadillo",
    Bat = "fallow:mobs/bat",
    Bee = "fallow:mobs/bee",
    Cat = "fallow:mobs/cat",
    Chicken = "fallow:mobs/chicken",
    Cod = "fallow:mobs/cod",
    Cow = "fallow:mobs/cow",
    Creeper = "fallow:mobs/creeper",
    GlowSquid = "fallow:mobs/glow_squid",
    Goat = "fallow:mobs/goat",
    Husk = "fallow:mobs/husk",
    IronGolem = "fallow:mobs/iron_golem",
    MagmaCube = "fallow:mobs/magma_cube",
    Mooshroom = "fallow:mobs/mooshroom",
    Ocelot = "fallow:mobs/ocelot",
    Pig = "fallow:mobs/pig",
    Piglin = "fallow:mobs/piglin",
    PiglinBrute = "fallow:mobs/piglin_brute",
    Hoglin = "fallow:mobs/hoglin",
    PolarBear = "fallow:mobs/polar_bear",
    Pufferfish = "fallow:mobs/pufferfish",
    Rabbit = "fallow:mobs/rabbit",
    Salmon = "fallow:mobs/salmon",
    Sheep = "fallow:mobs/sheep",
    Slime = "fallow:mobs/slime",
    SnowGolem = "fallow:mobs/snow_golem",
    Squid = "fallow:mobs/squid",
    TropicalFish = "fallow:mobs/tropical_fish",
    Wolf = "fallow:mobs/wolf",
    Axolotl = "fallow:mobs/axolotl",
    CopperGolem = "fallow:mobs/copper_golem",
    Fox = "fallow:mobs/fox",
    Donkey = "fallow:mobs/donkey",
    Horse = "fallow:mobs/horse",
    Mule = "fallow:mobs/mule",
    Sniffer = "fallow:mobs/sniffer",
    Zombie = "fallow:mobs/zombie",
);
