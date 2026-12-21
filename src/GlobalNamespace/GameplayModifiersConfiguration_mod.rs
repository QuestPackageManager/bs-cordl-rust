use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration")]
cordl_type! {
    #[il2cpp("", "GameplayModifiersConfiguration", feature = "GameplayModifiersConfiguration")]
    class GameplayModifiersConfiguration: __il::Il2CppObject {
        types {
            #[cfg(feature = "GameplayModifiersConfiguration+CutAngleTolerance")]
            pub CutAngleTolerance = crate::GlobalNamespace::GameplayModifiersConfiguration_CutAngleTolerance;
            #[cfg(feature = "GameplayModifiersConfiguration+NoteUniformScale")]
            pub NoteUniformScale = crate::GlobalNamespace::GameplayModifiersConfiguration_NoteUniformScale;
            #[cfg(feature = "GameplayModifiersConfiguration+SongSpeed")]
            pub SongSpeed = crate::GlobalNamespace::GameplayModifiersConfiguration_SongSpeed;
        }
    }
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+CutAngleTolerance")]
cordl_type! {
    #[il2cpp("", "GameplayModifiersConfiguration/CutAngleTolerance", feature = "GameplayModifiersConfiguration+CutAngleTolerance")]
    class GameplayModifiersConfiguration_CutAngleTolerance: __il::Il2CppObject {
        consts {
            kDefault: f32 = 60f32;
            kStrict: f32 = 40f32;
        }
    }
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+NoteUniformScale")]
cordl_type! {
    #[il2cpp("", "GameplayModifiersConfiguration/NoteUniformScale", feature = "GameplayModifiersConfiguration+NoteUniformScale")]
    class GameplayModifiersConfiguration_NoteUniformScale: __il::Il2CppObject {
        consts {
            kDefault: f32 = 1f32;
            kSmall: f32 = 0.5f32;
        }
    }
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+SongSpeed")]
cordl_type! {
    #[il2cpp("", "GameplayModifiersConfiguration/SongSpeed", feature = "GameplayModifiersConfiguration+SongSpeed")]
    class GameplayModifiersConfiguration_SongSpeed: __il::Il2CppObject {
        consts {
            kFaster: f32 = 1.2f32;
            kNormal: f32 = 1f32;
            kSlower: f32 = 0.85f32;
            kSuperFast: f32 = 1.5f32;
        }
    }
}
