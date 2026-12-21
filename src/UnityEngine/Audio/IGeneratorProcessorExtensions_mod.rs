use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+IGeneratorProcessorExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IGeneratorProcessorExtensions", feature = "UnityEngine+Audio+IGeneratorProcessorExtensions")]
    class IGeneratorProcessorExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Audio+IGeneratorProcessorExtensions+JobStruct_1")]
            pub JobStruct_1<TUserProcessor> = crate::UnityEngine::Audio::IGeneratorProcessorExtensions_JobStruct_1<TUserProcessor>;
            #[cfg(feature = "UnityEngine+Audio+IGeneratorProcessorExtensions+ProcessArguments")]
            pub ProcessArguments = crate::UnityEngine::Audio::IGeneratorProcessorExtensions_ProcessArguments;
        }
        methods {
            static fn GetReflectionData<TUserProcessor>() -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+IGeneratorProcessorExtensions+JobStruct_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IGeneratorProcessorExtensions/JobStruct`1", feature = "UnityEngine+Audio+IGeneratorProcessorExtensions+JobStruct_1")]
    struct IGeneratorProcessorExtensions_JobStruct_1<TUserProcessor>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+Audio+IGeneratorProcessorExtensions+JobStruct_1+ExecuteJobFunction")]
            pub ExecuteJobFunction = crate::UnityEngine::Audio::IGeneratorProcessorExtensions_JobStruct_1_ExecuteJobFunction<TUserProcessor>;
            #[cfg(feature = "UnityEngine+Audio+IGeneratorProcessorExtensions+JobStruct_1+Storage")]
            pub Storage = crate::UnityEngine::Audio::IGeneratorProcessorExtensions_JobStruct_1_Storage<TUserProcessor>;
        }
        methods {
            static fn Execute(storage: __il::ByRefMut<crate::UnityEngine::Audio::IGeneratorProcessorExtensions_JobStruct_1_Storage<TUserProcessor>>, additionalPtr: crate::System::IntPtr, additionalPtr2: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            static fn Initialize();
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IGeneratorProcessorExtensions+JobStruct_1+ExecuteJobFunction"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IGeneratorProcessorExtensions/JobStruct`1/ExecuteJobFunction", feature = "UnityEngine+Audio+IGeneratorProcessorExtensions+JobStruct_1+ExecuteJobFunction")]
    class IGeneratorProcessorExtensions_JobStruct_1_ExecuteJobFunction<TUserProcessor>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(storage: __il::ByRefMut<crate::UnityEngine::Audio::IGeneratorProcessorExtensions_JobStruct_1_Storage<TUserProcessor>>, additionalPtr: crate::System::IntPtr, additionalPtr2: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(storage: __il::ByRefMut<crate::UnityEngine::Audio::IGeneratorProcessorExtensions_JobStruct_1_Storage<TUserProcessor>>, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(storage: __il::ByRefMut<crate::UnityEngine::Audio::IGeneratorProcessorExtensions_JobStruct_1_Storage<TUserProcessor>>, additionalPtr: crate::System::IntPtr, additionalPtr2: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+IGeneratorProcessorExtensions+JobStruct_1+Storage")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IGeneratorProcessorExtensions/JobStruct`1/Storage", feature = "UnityEngine+Audio+IGeneratorProcessorExtensions+JobStruct_1+Storage")]
    struct IGeneratorProcessorExtensions_JobStruct_1_Storage<TUserProcessor> {
        fields {
            pub Header: crate::UnityEngine::Audio::GeneratorInstance_GeneratorHeader,
            pub UserProcessor: TUserProcessor,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+IGeneratorProcessorExtensions+ProcessArguments")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IGeneratorProcessorExtensions/ProcessArguments", feature = "UnityEngine+Audio+IGeneratorProcessorExtensions+ProcessArguments")]
    struct IGeneratorProcessorExtensions_ProcessArguments {
        fields {
            pub Context: __il::Gc<__il::Il2CppObject>,
            pub AudioBuffer: __il::Gc<__il::Il2CppObject>,
            pub _cordl_Self: crate::Unity::Audio::Handle,
            pub FrameCount: i32,
            pub GeneratorArguments: crate::UnityEngine::Audio::GeneratorInstance_Arguments,
            pub Result: crate::UnityEngine::Audio::GeneratorInstance_Result,
        }
    }
}
