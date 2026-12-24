use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXSpaceableBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXSpaceableBinder", feature = "UnityEngine+VFX+Utility+VFXSpaceableBinder")]
    class VFXSpaceableBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, contract = VFXSpaceableBinder_Methods, marker = UnityObject {
        fields {
            pub Space: crate::UnityEngine::VFX::Utility::VFXSpaceableBinder_BinderSpace,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+Utility+VFXSpaceableBinder+BinderSpace")]
            pub BinderSpace = crate::UnityEngine::VFX::Utility::VFXSpaceableBinder_BinderSpace;
        }
        methods {
            inst fn ApplySpacePosition(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>, targetProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>, sourceWorldPosition: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            inst fn ApplySpacePositionNormal(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>, targetProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>, sourceTransform: __il::Gc<crate::UnityEngine::Transform>, position: __il::ByRefMut<crate::UnityEngine::Vector3>, normal: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn ApplySpaceTRS(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>, targetProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>, sourceTransform: __il::Gc<crate::UnityEngine::Transform>, position: __il::ByRefMut<crate::UnityEngine::Vector3>, eulerAngles: __il::ByRefMut<crate::UnityEngine::Vector3>, scale: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn ApplySpaceTS(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>, targetProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>, sourceTransform: __il::Gc<crate::UnityEngine::Transform>, position: __il::ByRefMut<crate::UnityEngine::Vector3>, scale: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn GetTargetSpace(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>, targetProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>) -> crate::UnityEngine::VFX::VFXSpace;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXSpaceableBinder+BinderSpace")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXSpaceableBinder/BinderSpace")]
    enum VFXSpaceableBinder_BinderSpace: i32 {
        Automatic = 0i32,
        Local = 2i32,
        World = 1i32,
    }
}
