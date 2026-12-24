use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXHierarchyAttributeMapBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXHierarchyAttributeMapBinder", feature = "UnityEngine+VFX+Utility+VFXHierarchyAttributeMapBinder")]
    class VFXHierarchyAttributeMapBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, marker = UnityObject {
        fields {
            pub m_BoneCount: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_PositionMap: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_TargetPositionMap: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_RadiusPositionMap: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub HierarchyRoot: __il::Gc<crate::UnityEngine::Transform>,
            pub DefaultRadius: f32,
            pub MaximumDepth: u32,
            pub Radius: crate::UnityEngine::VFX::Utility::VFXHierarchyAttributeMapBinder_RadiusMode,
            pub position: __il::Gc<crate::UnityEngine::Texture2D>,
            pub targetPosition: __il::Gc<crate::UnityEngine::Texture2D>,
            pub radius: __il::Gc<crate::UnityEngine::Texture2D>,
            pub bones: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::VFX::Utility::VFXHierarchyAttributeMapBinder_Bone>>,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+Utility+VFXHierarchyAttributeMapBinder+Bone")]
            pub Bone = crate::UnityEngine::VFX::Utility::VFXHierarchyAttributeMapBinder_Bone;
            #[cfg(feature = "UnityEngine+VFX+Utility+VFXHierarchyAttributeMapBinder+RadiusMode")]
            pub RadiusMode = crate::UnityEngine::VFX::Utility::VFXHierarchyAttributeMapBinder_RadiusMode;
        }
        methods {
            inst fn ChildrenOf(source: __il::Gc<crate::UnityEngine::Transform>, depth: u32) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::VFX::Utility::VFXHierarchyAttributeMapBinder_Bone>>;
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(7) fn OnEnable();
            inst fn OnValidate();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn UpdateData();
            inst fn UpdateHierarchy();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXHierarchyAttributeMapBinder+Bone")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXHierarchyAttributeMapBinder/Bone", feature = "UnityEngine+VFX+Utility+VFXHierarchyAttributeMapBinder+Bone")]
    struct VFXHierarchyAttributeMapBinder_Bone {
        fields {
            pub source: __il::Gc<crate::UnityEngine::Transform>,
            pub sourceRadius: f32,
            pub target: __il::Gc<crate::UnityEngine::Transform>,
            pub targetRadius: f32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXHierarchyAttributeMapBinder+RadiusMode")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXHierarchyAttributeMapBinder/RadiusMode")]
    enum VFXHierarchyAttributeMapBinder_RadiusMode: i32 {
        Fixed = 0i32,
        Interpolate = 1i32,
    }
}
