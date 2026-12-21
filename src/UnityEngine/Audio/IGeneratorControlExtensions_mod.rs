use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+IGeneratorControlExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IGeneratorControlExtensions", feature = "UnityEngine+Audio+IGeneratorControlExtensions")]
    class IGeneratorControlExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Audio+IGeneratorControlExtensions+JobStruct_2")]
            pub JobStruct_2<TUserControl, TUserProcessor> = crate::UnityEngine::Audio::IGeneratorControlExtensions_JobStruct_2<TUserControl, TUserProcessor>;
        }
        methods {
            static fn GetReflectionData<TUserControl, TUserGenerator>() -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+IGeneratorControlExtensions+JobStruct_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IGeneratorControlExtensions/JobStruct`2", feature = "UnityEngine+Audio+IGeneratorControlExtensions+JobStruct_2")]
    struct IGeneratorControlExtensions_JobStruct_2<TUserControl, TUserProcessor>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+Audio+IGeneratorControlExtensions+JobStruct_2+ControlStorage")]
            pub ControlStorage = crate::UnityEngine::Audio::IGeneratorControlExtensions_JobStruct_2_ControlStorage<TUserControl, TUserProcessor>;
            #[cfg(feature = "UnityEngine+Audio+IGeneratorControlExtensions+JobStruct_2+ExecuteJobFunction")]
            pub ExecuteJobFunction = crate::UnityEngine::Audio::IGeneratorControlExtensions_JobStruct_2_ExecuteJobFunction<TUserControl, TUserProcessor>;
        }
        methods {
            static fn Execute(storage: __il::ByRefMut<crate::UnityEngine::Audio::IGeneratorControlExtensions_JobStruct_2_ControlStorage<TUserControl, TUserProcessor>>, additionalPtr: crate::System::IntPtr, additionalPtr2: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            static fn Initialize();
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IGeneratorControlExtensions+JobStruct_2+ControlStorage"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IGeneratorControlExtensions/JobStruct`2/ControlStorage", feature = "UnityEngine+Audio+IGeneratorControlExtensions+JobStruct_2+ControlStorage")]
    struct IGeneratorControlExtensions_JobStruct_2_ControlStorage<TUserControl, TUserProcessor> {
        fields {
            pub HeaderAndProcessor: crate::UnityEngine::Audio::IGeneratorProcessorExtensions_JobStruct_1_Storage<TUserProcessor>,
            pub UserControl: TUserControl,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IGeneratorControlExtensions+JobStruct_2+ExecuteJobFunction"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IGeneratorControlExtensions/JobStruct`2/ExecuteJobFunction", feature = "UnityEngine+Audio+IGeneratorControlExtensions+JobStruct_2+ExecuteJobFunction")]
    class IGeneratorControlExtensions_JobStruct_2_ExecuteJobFunction<TUserControl, TUserProcessor>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(storage: __il::ByRefMut<crate::UnityEngine::Audio::IGeneratorControlExtensions_JobStruct_2_ControlStorage<TUserControl, TUserProcessor>>, additionalPtr: crate::System::IntPtr, additionalPtr2: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(storage: __il::ByRefMut<crate::UnityEngine::Audio::IGeneratorControlExtensions_JobStruct_2_ControlStorage<TUserControl, TUserProcessor>>, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(storage: __il::ByRefMut<crate::UnityEngine::Audio::IGeneratorControlExtensions_JobStruct_2_ControlStorage<TUserControl, TUserProcessor>>, additionalPtr: crate::System::IntPtr, additionalPtr2: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
