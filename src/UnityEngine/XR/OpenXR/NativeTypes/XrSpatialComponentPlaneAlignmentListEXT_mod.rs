use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialComponentPlaneAlignmentListEXT"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialComponentPlaneAlignmentListEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialComponentPlaneAlignmentListEXT")]
    struct XrSpatialComponentPlaneAlignmentListEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _planeAlignmentCount_k__BackingField: u32,
            pub _planeAlignments_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor_Il2CppObject_NativeArray_1_2(next: __il::Gc<__il::Il2CppObject>, planeAlignments: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPlaneAlignmentEXT>) = ".ctor";
            inst fn _ctor_Il2CppObject_NativeArray_1_ReadOnly4(next: __il::Gc<__il::Il2CppObject>, planeAlignments: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPlaneAlignmentEXT>) = ".ctor";
            inst fn _ctor_Il2CppObject_u32_Il2CppObject0(next: __il::Gc<__il::Il2CppObject>, planeAlignmentCount: u32, planeAlignments: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_NativeArray_1_3(planeAlignments: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPlaneAlignmentEXT>) = ".ctor";
            inst fn _ctor_NativeArray_1_ReadOnly5(planeAlignments: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPlaneAlignmentEXT>) = ".ctor";
            inst fn _ctor_u32_Il2CppObject1(planeAlignmentCount: u32, planeAlignments: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_planeAlignmentCount() -> u32;
            inst fn get_planeAlignments() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
