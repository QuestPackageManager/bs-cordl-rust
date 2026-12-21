use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CompositeLightControllerData")]
cordl_type! {
    #[il2cpp("", "CompositeLightControllerData", feature = "CompositeLightControllerData")]
    class CompositeLightControllerData: __il::Il2CppObject {
        fields {
            pub _children: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _lightGroupSO: __il::Gc<crate::GlobalNamespace::LightGroupSO>,
            pub _defaultTransformTarget: __il::Gc<crate::UnityEngine::Transform>,
            pub _rotationXMirrored: bool,
            pub _rotationYMirrored: bool,
            pub _rotationZMirrored: bool,
            pub _translationXMirrored: bool,
            pub _translationYMirrored: bool,
            pub _translationZMirrored: bool,
            pub _floatFxTargets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::FloatFxTargetsBucket>>>,
            pub _colorTargets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ColorTargetsBucket>>>,
            pub _transformMode: crate::GlobalNamespace::CompositeTransformMode,
            pub _rotationTransformsX: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _rotationTransformsY: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _rotationTransformsZ: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _translationTransformsX: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _translationTransformsY: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _translationTransformsZ: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
        }
        methods {
            inst fn IsValid() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_children() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>;
            inst fn get_colorTargets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ColorTargetsBucket>>>;
            inst fn get_defaultTransformTarget() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_floatFxTargets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::FloatFxTargetsBucket>>>;
            inst fn get_groupId() -> i32;
            inst fn get_lightGroupSO() -> __il::Gc<crate::GlobalNamespace::LightGroupSO>;
            inst fn get_rotationTransformsX() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>;
            inst fn get_rotationTransformsY() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>;
            inst fn get_rotationTransformsZ() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>;
            inst fn get_rotationXMirrored() -> bool;
            inst fn get_rotationYMirrored() -> bool;
            inst fn get_rotationZMirrored() -> bool;
            inst fn get_transformMode() -> crate::GlobalNamespace::CompositeTransformMode;
            inst fn get_translationTransformsX() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>;
            inst fn get_translationTransformsY() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>;
            inst fn get_translationTransformsZ() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>;
            inst fn get_translationXMirrored() -> bool;
            inst fn get_translationYMirrored() -> bool;
            inst fn get_translationZMirrored() -> bool;
        }
    }
}
