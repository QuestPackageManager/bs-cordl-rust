use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LufsMetering+CalculateRmsBlockJob")]
cordl_type! {
    #[il2cpp("LufsMetering", "CalculateRmsBlockJob", feature = "LufsMetering+CalculateRmsBlockJob")]
    struct CalculateRmsBlockJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub inputData: crate::Unity::Collections::NativeArray_1<f32>,
            pub outputData: f32,
        }
        methods {
            static fn Create(inputData: crate::Unity::Collections::NativeArray_1<f32>) -> crate::LufsMetering::CalculateRmsBlockJob;
            inst fn Execute();
        }
    }
}
