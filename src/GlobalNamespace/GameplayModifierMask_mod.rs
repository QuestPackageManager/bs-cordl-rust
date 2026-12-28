use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayModifierMask")]
cordl_type! {
    #[il2cpp("", "GameplayModifierMask")]
    enum GameplayModifierMask: u16 {
        None = 0u16,
        BatteryEnergy = 1u16,
        NoFail = 2u16,
        InstaFail = 4u16,
        NoObstacles = 8u16,
        NoBombs = 16u16,
        FastNotes = 32u16,
        StrictAngles = 64u16,
        DisappearingArrows = 128u16,
        FasterSong = 256u16,
        SlowerSong = 512u16,
        NoArrows = 1024u16,
        GhostNotes = 2048u16,
        SuperFastSong = 4096u16,
        ProMode = 8192u16,
        ZenMode = 16384u16,
        MakingGameEasier = 17944u16,
        SmallCubes = 32768u16,
        MakingGameHarder = 47584u16,
        All = 65535u16,
    }
}
