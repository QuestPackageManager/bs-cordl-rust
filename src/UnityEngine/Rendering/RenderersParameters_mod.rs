use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderersParameters")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderersParameters", feature = "UnityEngine+Rendering+RenderersParameters")]
    struct RenderersParameters {
        fields {
            pub lightmapScale: crate::UnityEngine::Rendering::RenderersParameters_ParamInfo,
            pub localToWorld: crate::UnityEngine::Rendering::RenderersParameters_ParamInfo,
            pub worldToLocal: crate::UnityEngine::Rendering::RenderersParameters_ParamInfo,
            pub matrixPreviousM: crate::UnityEngine::Rendering::RenderersParameters_ParamInfo,
            pub matrixPreviousMI: crate::UnityEngine::Rendering::RenderersParameters_ParamInfo,
            pub shCoefficients: crate::UnityEngine::Rendering::RenderersParameters_ParamInfo,
            pub rendererUserValues: crate::UnityEngine::Rendering::RenderersParameters_ParamInfo,
            pub boundingSphere: crate::UnityEngine::Rendering::RenderersParameters_ParamInfo,
            pub windParams: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderersParameters_ParamInfo>>,
            pub windHistoryParams: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderersParameters_ParamInfo>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderersParameters+Flags")]
            pub Flags = crate::UnityEngine::Rendering::RenderersParameters_Flags;
            #[cfg(feature = "UnityEngine+Rendering+RenderersParameters+ParamInfo")]
            pub ParamInfo = crate::UnityEngine::Rendering::RenderersParameters_ParamInfo;
            #[cfg(feature = "UnityEngine+Rendering+RenderersParameters+ParamNames")]
            pub ParamNames = crate::UnityEngine::Rendering::RenderersParameters_ParamNames;
        }
        methods {
            static fn CreateInstanceDataBuffer(flags: crate::UnityEngine::Rendering::RenderersParameters_Flags, instanceNumInfo: __il::ByRef<crate::UnityEngine::Rendering::InstanceNumInfo>) -> __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>;
            static fn __ctor_g__GetParamInfo_15_0(instanceDataBuffer: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>>, paramNameIdx: i32, assertOnFail: bool) -> crate::UnityEngine::Rendering::RenderersParameters_ParamInfo = "<.ctor>g__GetParamInfo|15_0";
            inst fn _ctor(instanceDataBuffer: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderersParameters+Flags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderersParameters/Flags")]
    enum RenderersParameters_Flags: i32 {
        None = 0i32,
        UseBoundingSphereParameter = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderersParameters+ParamInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderersParameters/ParamInfo", feature = "UnityEngine+Rendering+RenderersParameters+ParamInfo")]
    struct RenderersParameters_ParamInfo {
        fields {
            pub index: i32,
            pub gpuAddress: i32,
            pub uintOffset: i32,
        }
        methods {
            inst fn get_valid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderersParameters+ParamNames")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderersParameters/ParamNames", feature = "UnityEngine+Rendering+RenderersParameters+ParamNames")]
    class RenderersParameters_ParamNames: __il::Il2CppObject {}
}
