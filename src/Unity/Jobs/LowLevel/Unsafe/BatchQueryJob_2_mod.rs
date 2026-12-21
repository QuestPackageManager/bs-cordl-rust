use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+LowLevel+Unsafe+BatchQueryJob_2")]
cordl_type! {
    #[il2cpp("Unity.Jobs.LowLevel.Unsafe", "BatchQueryJob`2", feature = "Unity+Jobs+LowLevel+Unsafe+BatchQueryJob_2")]
    struct BatchQueryJob_2<CommandT, ResultT> {
        fields {
            pub commands: crate::Unity::Collections::NativeArray_1<CommandT>,
            pub results: crate::Unity::Collections::NativeArray_1<ResultT>,
        }
        methods {
            inst fn _ctor(commands: crate::Unity::Collections::NativeArray_1<CommandT>, results: crate::Unity::Collections::NativeArray_1<ResultT>) = ".ctor";
        }
    }
}
