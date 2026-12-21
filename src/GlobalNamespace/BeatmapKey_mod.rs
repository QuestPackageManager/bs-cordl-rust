use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapKey")]
cordl_type! {
    #[il2cpp("", "BeatmapKey", feature = "BeatmapKey")]
    struct BeatmapKey {
        implements {
            crate::System::IEquatable_1<crate::GlobalNamespace::BeatmapKey>,
        }
        fields {
            pub beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>,
            pub difficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub levelId: __il::Gc<__il::Il2CppString>,
            pub characteristic: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Equals_BeatmapKey0(other: crate::GlobalNamespace::BeatmapKey) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetIdentifier() -> __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>;
            inst fn IsValid() -> bool;
            inst fn SerializedName() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(levelId: __il::Gc<__il::Il2CppString>, beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, difficulty: crate::GlobalNamespace::BeatmapDifficulty) = ".ctor";
            static fn op_Equality(a: crate::GlobalNamespace::BeatmapKey, b: crate::GlobalNamespace::BeatmapKey) -> bool;
            static fn op_Inequality(a: crate::GlobalNamespace::BeatmapKey, b: crate::GlobalNamespace::BeatmapKey) -> bool;
        }
    }
}
