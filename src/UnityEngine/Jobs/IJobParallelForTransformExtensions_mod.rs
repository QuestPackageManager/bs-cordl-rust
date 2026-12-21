use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Jobs", "IJobParallelForTransformExtensions", feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions")]
    class IJobParallelForTransformExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1")]
            pub TransformParallelForLoopStruct_1<T> = crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1<T>;
        }
        methods {
            static fn GetReflectionData<T>() -> crate::System::IntPtr;
            static fn Schedule<T>(jobData: T, transforms: crate::UnityEngine::Jobs::TransformAccessArray, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleReadOnly<T>(jobData: T, transforms: crate::UnityEngine::Jobs::TransformAccessArray, batchSize: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Jobs", "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1", feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1")]
    struct IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+ExecuteJobFunction")]
            pub ExecuteJobFunction = crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_ExecuteJobFunction<T>;
            #[cfg(feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+TransformJobData")]
            pub TransformJobData = crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_TransformJobData<T>;
        }
        methods {
            static fn Execute(jobData: __il::ByRefMut<T>, jobData2: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            static fn Initialize();
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+ExecuteJobFunction"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Jobs", "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1/ExecuteJobFunction", feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+ExecuteJobFunction")]
    class IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_ExecuteJobFunction<T>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(jobData: __il::ByRefMut<T>, additionalPtr: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+TransformJobData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Jobs", "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1/TransformJobData", feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+TransformJobData")]
    struct IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_TransformJobData<T> {
        fields {
            pub TransformAccessArray: crate::System::IntPtr,
            pub IsReadOnly: i32,
        }
    }
}
