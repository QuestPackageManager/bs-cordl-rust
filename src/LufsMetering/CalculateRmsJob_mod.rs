use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LufsMetering+CalculateRmsJob")]
cordl_type! {
    #[il2cpp("LufsMetering", "CalculateRmsJob", feature = "LufsMetering+CalculateRmsJob")]
    struct CalculateRmsJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub inputData: crate::Unity::Collections::NativeArray_1<f32>,
            pub outputData: crate::Unity::Collections::NativeArray_1<f32>,
            pub step: f32,
            pub timeGate: f32,
            pub rate: i32,
        }
        methods {
            inst fn Execute(i: i32);
            inst fn _ctor(inputData: crate::Unity::Collections::NativeArray_1<f32>, outputData: crate::Unity::Collections::NativeArray_1<f32>, step: f32, timeGate: f32, rate: i32) = ".ctor";
        }
    }
}
