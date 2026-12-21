use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+IJobFilterExtensions")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobFilterExtensions", feature = "Unity+Jobs+IJobFilterExtensions")]
    class IJobFilterExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Jobs+IJobFilterExtensions+JobFilterProducer_1")]
            pub JobFilterProducer_1<T> = crate::Unity::Jobs::IJobFilterExtensions_JobFilterProducer_1<T>;
        }
        methods {
            static fn EarlyJobInit<T>();
            static fn GetReflectionData<T>() -> crate::System::IntPtr;
            static fn RunAppend<T>(jobData: T, indices: crate::Unity::Collections::NativeList_1<i32>, arrayLength: i32);
            static fn RunAppendByRef<T>(jobData: __il::ByRefMut<T>, indices: crate::Unity::Collections::NativeList_1<i32>, arrayLength: i32);
            static fn RunFilter<T>(jobData: T, indices: crate::Unity::Collections::NativeList_1<i32>);
            static fn RunFilterByRef<T>(jobData: __il::ByRefMut<T>, indices: crate::Unity::Collections::NativeList_1<i32>);
            static fn ScheduleAppend<T>(jobData: T, indices: crate::Unity::Collections::NativeList_1<i32>, arrayLength: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleAppendByRef<T>(jobData: __il::ByRefMut<T>, indices: crate::Unity::Collections::NativeList_1<i32>, arrayLength: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleFilter<T>(jobData: T, indices: crate::Unity::Collections::NativeList_1<i32>, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleFilterByRef<T>(jobData: __il::ByRefMut<T>, indices: crate::Unity::Collections::NativeList_1<i32>, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Jobs+IJobFilterExtensions+JobFilterProducer_1")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobFilterExtensions/JobFilterProducer`1", feature = "Unity+Jobs+IJobFilterExtensions+JobFilterProducer_1")]
    struct IJobFilterExtensions_JobFilterProducer_1<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "Unity+Jobs+IJobFilterExtensions+JobFilterProducer_1+ExecuteJobFunction")]
            pub ExecuteJobFunction = crate::Unity::Jobs::IJobFilterExtensions_JobFilterProducer_1_ExecuteJobFunction<T>;
            #[cfg(feature = "Unity+Jobs+IJobFilterExtensions+JobFilterProducer_1+JobWrapper")]
            pub JobWrapper = crate::Unity::Jobs::IJobFilterExtensions_JobFilterProducer_1_JobWrapper<T>;
        }
        methods {
            static fn Execute(jobWrapper: __il::ByRefMut<crate::Unity::Jobs::IJobFilterExtensions_JobFilterProducer_1_JobWrapper<T>>, additionalPtr: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            static fn ExecuteAppend(jobWrapper: __il::ByRefMut<crate::Unity::Jobs::IJobFilterExtensions_JobFilterProducer_1_JobWrapper<T>>, bufferRangePatchData: crate::System::IntPtr);
            static fn ExecuteFilter(jobWrapper: __il::ByRefMut<crate::Unity::Jobs::IJobFilterExtensions_JobFilterProducer_1_JobWrapper<T>>, bufferRangePatchData: crate::System::IntPtr);
            static fn Initialize();
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Jobs+IJobFilterExtensions+JobFilterProducer_1+ExecuteJobFunction"
)]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobFilterExtensions/JobFilterProducer`1/ExecuteJobFunction", feature = "Unity+Jobs+IJobFilterExtensions+JobFilterProducer_1+ExecuteJobFunction")]
    class IJobFilterExtensions_JobFilterProducer_1_ExecuteJobFunction<T>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(jobWrapper: __il::ByRefMut<crate::Unity::Jobs::IJobFilterExtensions_JobFilterProducer_1_JobWrapper<T>>, additionalPtr: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(jobWrapper: __il::ByRefMut<crate::Unity::Jobs::IJobFilterExtensions_JobFilterProducer_1_JobWrapper<T>>, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(jobWrapper: __il::ByRefMut<crate::Unity::Jobs::IJobFilterExtensions_JobFilterProducer_1_JobWrapper<T>>, additionalPtr: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Jobs+IJobFilterExtensions+JobFilterProducer_1+JobWrapper")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobFilterExtensions/JobFilterProducer`1/JobWrapper", feature = "Unity+Jobs+IJobFilterExtensions+JobFilterProducer_1+JobWrapper")]
    struct IJobFilterExtensions_JobFilterProducer_1_JobWrapper<T> {
        fields {
            pub outputIndices: crate::Unity::Collections::NativeList_1<i32>,
            pub appendCount: i32,
            pub JobData: T,
        }
    }
}
