use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundNonLightInstancedGroupRenderer")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundNonLightInstancedGroupRenderer", feature = "BloomPrePassBackgroundNonLightInstancedGroupRenderer")]
    class BloomPrePassBackgroundNonLightInstancedGroupRenderer: crate::GlobalNamespace::BloomPrePassNonLightPass, marker = UnityObject {
        fields {
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _renderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BloomPrePassBackgroundNonLightRenderer>>>,
            pub _supportedProperties: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BloomPrePassBackgroundNonLightInstancedGroupRenderer_SupportedProperty>>>,
            pub _reusableFloatArrays: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppArray<f32>>>>,
            pub _reusableVectorArrays: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>>>,
            pub _reusableMatrixArrays: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>>>,
            pub _reusableArraysSize: i32,
            pub _reusableSetMaterialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub _reusableGetMaterialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
        }
        consts {
            kInternalMatricesCachingId: &'static str = "INTERNAL_MATRICES";
        }
        types {
            #[cfg(feature = "BloomPrePassBackgroundNonLightInstancedGroupRenderer+PropertyType")]
            pub PropertyType = crate::GlobalNamespace::BloomPrePassBackgroundNonLightInstancedGroupRenderer_PropertyType;
            #[cfg(feature = "BloomPrePassBackgroundNonLightInstancedGroupRenderer+SupportedProperty")]
            pub SupportedProperty = crate::GlobalNamespace::BloomPrePassBackgroundNonLightInstancedGroupRenderer_SupportedProperty;
        }
        methods {
            inst fn AutoFillRenderers();
            inst fn Awake();
            inst fn GetCachedFloatArray(propertyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn GetCachedMatrixArray(propertyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>;
            inst fn GetCachedVectorArray(propertyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>;
            inst fn InitIfNeeded();
            ctor fn New();
            virtual(7) fn Render(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, dest: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, viewMatrix: crate::UnityEngine::Matrix4x4, projectionMatrix: crate::UnityEngine::Matrix4x4);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BloomPrePassBackgroundNonLightInstancedGroupRenderer+PropertyType")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundNonLightInstancedGroupRenderer/PropertyType")]
    enum BloomPrePassBackgroundNonLightInstancedGroupRenderer_PropertyType: i32 {
        Color = 2i32,
        Float = 0i32,
        Matrix4x4 = 3i32,
        Vector = 1i32,
    }
}
#[cfg(
    feature = "cordl_class_BloomPrePassBackgroundNonLightInstancedGroupRenderer+SupportedProperty"
)]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundNonLightInstancedGroupRenderer/SupportedProperty", feature = "BloomPrePassBackgroundNonLightInstancedGroupRenderer+SupportedProperty")]
    class BloomPrePassBackgroundNonLightInstancedGroupRenderer_SupportedProperty: __il::Il2CppObject {
        fields {
            pub propertyType: crate::GlobalNamespace::BloomPrePassBackgroundNonLightInstancedGroupRenderer_PropertyType,
            pub propertyName: __il::Gc<__il::Il2CppString>,
            pub propertyId: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
