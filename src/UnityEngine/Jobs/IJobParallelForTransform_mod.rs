use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransform")]
cordl_type! {
    #[il2cpp("UnityEngine.Jobs", "IJobParallelForTransform", feature = "UnityEngine+Jobs+IJobParallelForTransform")]
    interface IJobParallelForTransform, contract = IJobParallelForTransform_Methods {
        methods {
            virtual(0) fn Execute(index: i32, transform: crate::UnityEngine::Jobs::TransformAccess);
        }
    }
}
