use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberTypeExtensions")]
cordl_type! {
    #[il2cpp("", "SaberTypeExtensions", feature = "SaberTypeExtensions")]
    class SaberTypeExtensions: __il::Il2CppObject {
        methods {
            static fn MainSaber(leftHanded: bool) -> crate::GlobalNamespace::SaberType;
            static fn MatchesColorType(saberType: crate::GlobalNamespace::SaberType, colorType: crate::GlobalNamespace::ColorType) -> bool;
            static fn Node(saberType: crate::GlobalNamespace::SaberType) -> crate::UnityEngine::XR::XRNode;
            static fn ToColorType(saberType: crate::GlobalNamespace::SaberType) -> crate::GlobalNamespace::ColorType;
            static fn ToHandString(saberType: crate::GlobalNamespace::SaberType) -> __il::Gc<__il::Il2CppString>;
            static fn ToSaberType(colorType: crate::GlobalNamespace::ColorType) -> crate::GlobalNamespace::SaberType;
        }
    }
}
