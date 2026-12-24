use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXMultiplePositionBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXMultiplePositionBinder", feature = "UnityEngine+VFX+Utility+VFXMultiplePositionBinder")]
    class VFXMultiplePositionBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, marker = UnityObject {
        fields {
            pub PositionMapProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub PositionCountProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Targets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub EveryFrame: bool,
            pub positionMap: __il::Gc<crate::UnityEngine::Texture2D>,
            pub count: i32,
        }
        methods {
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(7) fn OnEnable();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn UpdateTexture();
            inst fn _ctor() = ".ctor";
        }
    }
}
