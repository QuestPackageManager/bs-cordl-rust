use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputProcessorExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IRootOutputProcessorExtensions", feature = "UnityEngine+Audio+IRootOutputProcessorExtensions")]
    class IRootOutputProcessorExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Audio+IRootOutputProcessorExtensions+JobStruct_1")]
            pub JobStruct_1<TUserProcessor> = crate::UnityEngine::Audio::IRootOutputProcessorExtensions_JobStruct_1<TUserProcessor>;
            #[cfg(feature = "UnityEngine+Audio+IRootOutputProcessorExtensions+ProcessPhaseUpdateArguments")]
            pub ProcessPhaseUpdateArguments = crate::UnityEngine::Audio::IRootOutputProcessorExtensions_ProcessPhaseUpdateArguments;
        }
        methods {
            static fn GetReflectionData<T>() -> crate::System::IntPtr;
            static fn InitializeRootOutputHandle(header: __il::Gc<__il::Il2CppObject>, control: __il::Gc<__il::Il2CppObject>, flags: crate::UnityEngine::Audio::ProcessorInstance_InitializationFlags);
            static fn InternalInitializeRootOutputHandle(header: __il::Gc<__il::Il2CppObject>, control: __il::Gc<__il::Il2CppObject>, flags: crate::UnityEngine::Audio::ProcessorInstance_InitializationFlags);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputProcessorExtensions+JobStruct_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IRootOutputProcessorExtensions/JobStruct`1", feature = "UnityEngine+Audio+IRootOutputProcessorExtensions+JobStruct_1")]
    struct IRootOutputProcessorExtensions_JobStruct_1<TUserProcessor>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+Audio+IRootOutputProcessorExtensions+JobStruct_1+ExecuteJobFunction")]
            pub ExecuteJobFunction = crate::UnityEngine::Audio::IRootOutputProcessorExtensions_JobStruct_1_ExecuteJobFunction<TUserProcessor>;
            #[cfg(feature = "UnityEngine+Audio+IRootOutputProcessorExtensions+JobStruct_1+Storage")]
            pub Storage = crate::UnityEngine::Audio::IRootOutputProcessorExtensions_JobStruct_1_Storage<TUserProcessor>;
        }
        methods {
            static fn Execute(storage: __il::ByRefMut<crate::UnityEngine::Audio::IRootOutputProcessorExtensions_JobStruct_1_Storage<TUserProcessor>>, additionalPtr: crate::System::IntPtr, processorFunction: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            static fn Initialize();
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputProcessorExtensions+JobStruct_1+ExecuteJobFunction"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IRootOutputProcessorExtensions/JobStruct`1/ExecuteJobFunction", feature = "UnityEngine+Audio+IRootOutputProcessorExtensions+JobStruct_1+ExecuteJobFunction")]
    class IRootOutputProcessorExtensions_JobStruct_1_ExecuteJobFunction<TUserProcessor>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(storage: __il::ByRefMut<crate::UnityEngine::Audio::IRootOutputProcessorExtensions_JobStruct_1_Storage<TUserProcessor>>, additionalPtr: crate::System::IntPtr, additionalPtr2: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(storage: __il::ByRefMut<crate::UnityEngine::Audio::IRootOutputProcessorExtensions_JobStruct_1_Storage<TUserProcessor>>, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(storage: __il::ByRefMut<crate::UnityEngine::Audio::IRootOutputProcessorExtensions_JobStruct_1_Storage<TUserProcessor>>, additionalPtr: crate::System::IntPtr, additionalPtr2: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputProcessorExtensions+JobStruct_1+Storage")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IRootOutputProcessorExtensions/JobStruct`1/Storage", feature = "UnityEngine+Audio+IRootOutputProcessorExtensions+JobStruct_1+Storage")]
    struct IRootOutputProcessorExtensions_JobStruct_1_Storage<TUserProcessor> {
        fields {
            pub Header: crate::UnityEngine::Audio::ProcessorHeader,
            pub UserProcessor: TUserProcessor,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputProcessorExtensions+ProcessPhaseUpdateArguments"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IRootOutputProcessorExtensions/ProcessPhaseUpdateArguments", feature = "UnityEngine+Audio+IRootOutputProcessorExtensions+ProcessPhaseUpdateArguments")]
    struct IRootOutputProcessorExtensions_ProcessPhaseUpdateArguments {
        fields {
            pub Context: __il::Gc<__il::Il2CppObject>,
            pub InOut: crate::Unity::Jobs::JobHandle,
            pub _cordl_Self: crate::Unity::Audio::Handle,
            pub AudioBuffer: __il::Gc<__il::Il2CppObject>,
            pub OutputFrameCount: i32,
            pub OutputChannelCount: i32,
        }
    }
}
