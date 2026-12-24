use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Renderer")]
cordl_type! {
    #[il2cpp("UnityEngine", "Renderer", feature = "UnityEngine+Renderer")]
    class Renderer: crate::UnityEngine::Component, marker = UnityObject {
        methods {
            inst fn CopySharedMaterialArray(m: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>);
            static fn CopySharedMaterialArray_Injected(_unity_self: crate::System::IntPtr, m: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>);
            inst fn GetLightmapST(lt: crate::UnityEngineInternal::LightmapType) -> crate::UnityEngine::Vector4;
            static fn GetLightmapST_Injected(_unity_self: crate::System::IntPtr, lt: crate::UnityEngineInternal::LightmapType, ret: __il::ByRefMut<crate::UnityEngine::Vector4>);
            inst fn GetMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn GetMaterialArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>;
            static fn GetMaterialArray_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>;
            inst fn GetMaterialCount() -> i32;
            static fn GetMaterialCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            static fn GetMaterial_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn GetPropertyBlock(properties: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>);
            inst fn GetSharedMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn GetSharedMaterialArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>;
            static fn GetSharedMaterialArray_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>;
            static fn GetSharedMaterial_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn GetSharedMaterials(m: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>);
            inst fn Internal_GetPropertyBlock(dest: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>);
            static fn Internal_GetPropertyBlock_Injected(_unity_self: crate::System::IntPtr, dest: crate::System::IntPtr);
            inst fn Internal_SetPropertyBlock(properties: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>);
            static fn Internal_SetPropertyBlock_Injected(_unity_self: crate::System::IntPtr, properties: crate::System::IntPtr);
            ctor fn New();
            inst fn SetMaterial(m: __il::Gc<crate::UnityEngine::Material>);
            inst fn SetMaterialArray_Il2CppArray1(m: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>) = "SetMaterialArray";
            static fn SetMaterialArray_Injected(_unity_self: crate::System::IntPtr, m: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>, length: i32);
            inst fn SetMaterialArray_i32_0(m: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>, length: i32) = "SetMaterialArray";
            static fn SetMaterial_Injected(_unity_self: crate::System::IntPtr, m: crate::System::IntPtr);
            inst fn SetPropertyBlock(properties: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>);
            inst fn _ctor() = ".ctor";
            inst fn get_bounds() -> crate::UnityEngine::Bounds;
            static fn get_bounds_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bounds>);
            inst fn get_enabled() -> bool;
            static fn get_enabled_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_isPartOfStaticBatch() -> bool;
            static fn get_isPartOfStaticBatch_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_isVisible() -> bool;
            static fn get_isVisible_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_lightmapScaleOffset() -> crate::UnityEngine::Vector4;
            inst fn get_material() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_materials() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>;
            inst fn get_sharedMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_sharedMaterials() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>;
            inst fn get_sortingGroupID() -> i32;
            static fn get_sortingGroupID_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_sortingGroupOrder() -> i32;
            static fn get_sortingGroupOrder_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_sortingLayerID() -> i32;
            static fn get_sortingLayerID_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_sortingOrder() -> i32;
            static fn get_sortingOrder_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn set_allowGPUDrivenRendering(value: bool);
            static fn set_allowGPUDrivenRendering_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_allowOcclusionWhenDynamic(value: bool);
            static fn set_allowOcclusionWhenDynamic_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_bounds(value: crate::UnityEngine::Bounds);
            static fn set_bounds_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Bounds>);
            inst fn set_enabled(value: bool);
            static fn set_enabled_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_lightProbeUsage(value: crate::UnityEngine::Rendering::LightProbeUsage);
            static fn set_lightProbeUsage_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Rendering::LightProbeUsage);
            inst fn set_localBounds(value: crate::UnityEngine::Bounds);
            static fn set_localBounds_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Bounds>);
            inst fn set_material(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_materials(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>);
            inst fn set_motionVectorGenerationMode(value: crate::UnityEngine::MotionVectorGenerationMode);
            static fn set_motionVectorGenerationMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::MotionVectorGenerationMode);
            inst fn set_receiveShadows(value: bool);
            static fn set_receiveShadows_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_reflectionProbeUsage(value: crate::UnityEngine::Rendering::ReflectionProbeUsage);
            static fn set_reflectionProbeUsage_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Rendering::ReflectionProbeUsage);
            inst fn set_shadowCastingMode(value: crate::UnityEngine::Rendering::ShadowCastingMode);
            static fn set_shadowCastingMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Rendering::ShadowCastingMode);
            inst fn set_sharedMaterial(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_sharedMaterials(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>);
            inst fn set_smallMeshCulling(value: bool);
            static fn set_smallMeshCulling_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_sortingLayerID(value: i32);
            static fn set_sortingLayerID_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_sortingOrder(value: i32);
            static fn set_sortingOrder_Injected(_unity_self: crate::System::IntPtr, value: i32);
        }
    }
}
