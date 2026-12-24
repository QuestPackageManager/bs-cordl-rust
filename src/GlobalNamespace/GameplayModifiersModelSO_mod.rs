use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayModifiersModelSO")]
cordl_type! {
    #[il2cpp("", "GameplayModifiersModelSO", feature = "GameplayModifiersModelSO")]
    class GameplayModifiersModelSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _batteryEnergy: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _instaFail: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _noObstacles: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _noBombs: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _fastNotes: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _strictAngles: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _disappearingArrows: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _fasterSong: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _slowerSong: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _noArrows: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _ghostNotes: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _noFailOn0Energy: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _superFastSong: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _proMode: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _zenMode: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _smallCubes: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _gameplayModifierGetters: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>, __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO_GameplayModifierBoolGetter>>>,
        }
        consts {
            kMaxPossibleMultiplier: f32 = 1.21f32;
        }
        types {
            #[cfg(feature = "GameplayModifiersModelSO+GameplayModifierBoolGetter")]
            pub GameplayModifierBoolGetter = crate::GlobalNamespace::GameplayModifiersModelSO_GameplayModifierBoolGetter;
        }
        methods {
            inst fn CreateGameplayModifiers(valueGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>, bool>>) -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
            inst fn CreateModifierParamsList(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>>>;
            inst fn GetGameplayModifierParams(modifier: crate::GlobalNamespace::GameplayModifierMask) -> __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>;
            inst fn GetModifiedScoreForGameplayModifiers(multipliedScore: i32, modifierParams: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>>>, energy: f32) -> i32;
            inst fn GetModifierBoolValue(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, gameplayModifierParams: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>) -> bool;
            inst fn GetSongSpeedFromValueGetter(valueGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>, bool>>) -> crate::GlobalNamespace::GameplayModifiers_SongSpeed;
            inst fn GetTotalMultiplier(modifierParams: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>>>, energy: f32) -> f32;
            inst fn MaxModifiedScoreForMaxMultipliedScore_GameplayModifiersModelSO_f32_1(maxMultipliedScore: i32, modifierParams: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>>>, gameplayModifiersModel: __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>, energy: f32) -> i32 = "MaxModifiedScoreForMaxMultipliedScore";
            inst fn MaxModifiedScoreForMaxMultipliedScore_f32_0(maxMultipliedScore: i32, modifierParams: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>>>, energy: f32) -> i32 = "MaxModifiedScoreForMaxMultipliedScore";
            ctor fn New();
            virtual(4) fn OnEnable();
            inst fn _ctor() = ".ctor";
            inst fn get_gameplayModifierGetters() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>, __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO_GameplayModifierBoolGetter>>>;
        }
    }
}
#[cfg(feature = "cordl_class_GameplayModifiersModelSO+GameplayModifierBoolGetter")]
cordl_type! {
    #[il2cpp("", "GameplayModifiersModelSO/GameplayModifierBoolGetter", feature = "GameplayModifiersModelSO+GameplayModifierBoolGetter")]
    class GameplayModifiersModelSO_GameplayModifierBoolGetter: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
