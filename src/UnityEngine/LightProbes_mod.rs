use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LightProbes")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightProbes", feature = "UnityEngine+LightProbes")]
    class LightProbes: crate::UnityEngine::Object, marker = UnityObject {
        types {
            #[cfg(feature = "UnityEngine+LightProbes+Hash128IntPair")]
            pub Hash128IntPair = crate::UnityEngine::LightProbes_Hash128IntPair;
        }
        methods {
            static fn AreLightProbesAllowed(renderer: __il::Gc<crate::UnityEngine::Renderer>) -> bool;
            static fn AreLightProbesAllowed_Injected(renderer: crate::System::IntPtr) -> bool;
            static fn CalculateInterpolatedLightAndOcclusionProbes_Il2CppArray_Il2CppArray_Il2CppArray0(positions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, lightProbes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::SphericalHarmonicsL2>>, occlusionProbes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>) = "CalculateInterpolatedLightAndOcclusionProbes";
            static fn CalculateInterpolatedLightAndOcclusionProbes_Internal(positions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, positionsCount: i32, lightProbes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::SphericalHarmonicsL2>>, occlusionProbes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>);
            static fn CalculateInterpolatedLightAndOcclusionProbes_Internal_Injected(positions: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, positionsCount: i32, lightProbes: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, occlusionProbes: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn CalculateInterpolatedLightAndOcclusionProbes_List_1_List_1_List_1_1(positions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, lightProbes: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::SphericalHarmonicsL2>>, occlusionProbes: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>) = "CalculateInterpolatedLightAndOcclusionProbes";
            static fn GetCount() -> i32;
            static fn GetInstantiatedLightProbesForScene(scene: crate::UnityEngine::SceneManagement::Scene) -> __il::Gc<crate::UnityEngine::LightProbes>;
            static fn GetInstantiatedLightProbesForScene_Injected(scene: __il::ByRef<crate::UnityEngine::SceneManagement::Scene>) -> crate::System::IntPtr;
            inst fn GetInterpolatedLightProbe(position: crate::UnityEngine::Vector3, renderer: __il::Gc<crate::UnityEngine::Renderer>, coefficients: __il::Gc<__il::Il2CppArray<f32>>);
            static fn GetInterpolatedProbe(position: crate::UnityEngine::Vector3, renderer: __il::Gc<crate::UnityEngine::Renderer>, probe: __il::ByRefMut<crate::UnityEngine::Rendering::SphericalHarmonicsL2>);
            static fn GetInterpolatedProbe_Injected(position: __il::ByRef<crate::UnityEngine::Vector3>, renderer: crate::System::IntPtr, probe: __il::ByRefMut<crate::UnityEngine::Rendering::SphericalHarmonicsL2>);
            inst fn GetPositionsSelf() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            static fn GetPositionsSelf_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            static fn GetSharedLightProbesForScene(scene: crate::UnityEngine::SceneManagement::Scene) -> __il::Gc<crate::UnityEngine::LightProbes>;
            static fn GetSharedLightProbesForScene_Injected(scene: __il::ByRef<crate::UnityEngine::SceneManagement::Scene>) -> crate::System::IntPtr;
            static fn Internal_CallLightProbesUpdatedFunction();
            static fn Internal_CallNeedsRetetrahedralizationFunction();
            static fn Internal_CallTetrahedralizationCompletedFunction();
            static fn Internal_Create(_cordl_self: __il::Gc<crate::UnityEngine::LightProbes>);
            ctor fn New();
            inst fn SetBakedCoefficients_Internal(coefficients: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::SphericalHarmonicsL2>>);
            static fn SetBakedCoefficients_Internal_Injected(_unity_self: crate::System::IntPtr, coefficients: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn SetPositionsSelf(positions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, checkForDuplicatePositions: bool) -> bool;
            static fn SetPositionsSelf_Injected(_unity_self: crate::System::IntPtr, positions: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, checkForDuplicatePositions: bool) -> bool;
            static fn Tetrahedralize();
            static fn TetrahedralizeAsync();
            inst fn _ctor() = ".ctor";
            static fn add_lightProbesUpdated(value: __il::Gc<crate::System::Action>);
            static fn add_needsRetetrahedralization(value: __il::Gc<crate::System::Action>);
            static fn add_tetrahedralizationCompleted(value: __il::Gc<crate::System::Action>);
            inst fn get_bakedLightOcclusion() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::LightProbeOcclusion>>;
            static fn get_bakedLightOcclusion_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn get_bakedProbes() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::SphericalHarmonicsL2>>;
            static fn get_bakedProbes_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn get_boundingBox() -> crate::UnityEngine::Bounds;
            static fn get_boundingBox_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bounds>);
            inst fn get_cellCount() -> i32;
            inst fn get_cellCountSelf() -> i32;
            static fn get_cellCountSelf_Injected(_unity_self: crate::System::IntPtr) -> i32;
            static fn get_cellCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_coefficients() -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn get_count() -> i32;
            inst fn get_countSelf() -> i32;
            static fn get_countSelf_Injected(_unity_self: crate::System::IntPtr) -> i32;
            static fn get_count_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_hullRays() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            static fn get_hullRays_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn get_nonTetrahedralizedProbeSetIndexMap() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::LightProbes_Hash128IntPair>>;
            static fn get_nonTetrahedralizedProbeSetIndexMap_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn get_positions() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            static fn get_positions_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn get_probeSets() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProbeSetIndex>>;
            static fn get_probeSets_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn get_tetrahedra() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Tetrahedron>>;
            static fn get_tetrahedra_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            static fn remove_lightProbesUpdated(value: __il::Gc<crate::System::Action>);
            static fn remove_needsRetetrahedralization(value: __il::Gc<crate::System::Action>);
            static fn remove_tetrahedralizationCompleted(value: __il::Gc<crate::System::Action>);
            inst fn set_bakedLightOcclusion(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::LightProbeOcclusion>>);
            static fn set_bakedLightOcclusion_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_bakedProbes(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::SphericalHarmonicsL2>>);
            static fn set_bakedProbes_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_boundingBox(value: crate::UnityEngine::Bounds);
            static fn set_boundingBox_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Bounds>);
            inst fn set_coefficients(value: __il::Gc<__il::Il2CppArray<f32>>);
            inst fn set_hullRays(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>);
            static fn set_hullRays_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_nonTetrahedralizedProbeSetIndexMap(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::LightProbes_Hash128IntPair>>);
            static fn set_nonTetrahedralizedProbeSetIndexMap_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_positions(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>);
            static fn set_positions_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_probeSets(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProbeSetIndex>>);
            static fn set_probeSets_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_tetrahedra(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Tetrahedron>>);
            static fn set_tetrahedra_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LightProbes+Hash128IntPair")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightProbes/Hash128IntPair", feature = "UnityEngine+LightProbes+Hash128IntPair")]
    struct LightProbes_Hash128IntPair {
        fields {
            pub Hash: crate::UnityEngine::Hash128,
            pub Value: i32,
        }
    }
}
