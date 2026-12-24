use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PerceivedLoudnessSO")]
cordl_type! {
    #[il2cpp("", "PerceivedLoudnessSO", feature = "PerceivedLoudnessSO")]
    class PerceivedLoudnessSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub _perceivedLoudnessPerLevel: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PerceivedLoudnessSO_PerceivedLevelLoudnessPair>>>,
        }
        types {
            #[cfg(feature = "PerceivedLoudnessSO+PerceivedLevelLoudnessPair")]
            pub PerceivedLevelLoudnessPair = crate::GlobalNamespace::PerceivedLoudnessSO_PerceivedLevelLoudnessPair;
        }
        methods {
            inst fn GetLoudnessData(levelId: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<f32>;
            ctor fn New();
            inst fn SetLoudnessData(loudnessPairs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PerceivedLoudnessSO_PerceivedLevelLoudnessPair>>>);
            inst fn ToDictionary() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PerceivedLoudnessSO_PerceivedLevelLoudnessPair>>>;
            inst fn _ctor() = ".ctor";
            inst fn get_perceivedLoudnessPairs() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PerceivedLoudnessSO_PerceivedLevelLoudnessPair>>>;
        }
    }
}
#[cfg(feature = "cordl_class_PerceivedLoudnessSO+PerceivedLevelLoudnessPair")]
cordl_type! {
    #[il2cpp("", "PerceivedLoudnessSO/PerceivedLevelLoudnessPair", feature = "PerceivedLoudnessSO+PerceivedLevelLoudnessPair")]
    class PerceivedLoudnessSO_PerceivedLevelLoudnessPair: __il::Il2CppObject {
        fields {
            pub _levelId: __il::Gc<__il::Il2CppString>,
            pub _perceivedLoudness: f32,
            pub _checkSum: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(levelId: __il::Gc<__il::Il2CppString>);
            inst fn SetLoudness(newPerceivedLoudness: f32, newChecksum: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(levelId: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_checksum() -> __il::Gc<__il::Il2CppString>;
            inst fn get_levelId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_perceivedLoudness() -> f32;
        }
    }
}
