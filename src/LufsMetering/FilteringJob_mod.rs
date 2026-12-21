use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LufsMetering+FilteringJob")]
cordl_type! {
    #[il2cpp("LufsMetering", "FilteringJob", feature = "LufsMetering+FilteringJob")]
    struct FilteringJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub inputData: crate::Unity::Collections::NativeArray_1<f32>,
            pub coefficients: crate::LufsMetering::FilterCoefficients,
            pub outputData: crate::Unity::Collections::NativeArray_1<f32>,
        }
        methods {
            inst fn Execute();
            inst fn _ctor(inputData: crate::Unity::Collections::NativeArray_1<f32>, outputData: crate::Unity::Collections::NativeArray_1<f32>, coefficients: crate::LufsMetering::FilterCoefficients) = ".ctor";
        }
    }
}
