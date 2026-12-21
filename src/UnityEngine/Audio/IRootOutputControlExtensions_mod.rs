use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IRootOutputControlExtensions", feature = "UnityEngine+Audio+IRootOutputControlExtensions")]
    class IRootOutputControlExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2")]
            pub JobStruct_2<TUserControl, TUserProcessor> = crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2<TUserControl, TUserProcessor>;
        }
        methods {
            static fn GetReflectionData<TUserControl, TUserProcessor>() -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IRootOutputControlExtensions/JobStruct`2", feature = "UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2")]
    struct IRootOutputControlExtensions_JobStruct_2<TUserControl, TUserProcessor>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ControlStorage")]
            pub ControlStorage = crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<TUserControl, TUserProcessor>;
            #[cfg(feature = "UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ExecuteJobFunction")]
            pub ExecuteJobFunction = crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ExecuteJobFunction<TUserControl, TUserProcessor>;
        }
        methods {
            static fn Execute(storage: __il::ByRefMut<crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<TUserControl, TUserProcessor>>, additionalPtr: crate::System::IntPtr, additionalPtr2: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            static fn Initialize();
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ControlStorage"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IRootOutputControlExtensions/JobStruct`2/ControlStorage", feature = "UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ControlStorage")]
    struct IRootOutputControlExtensions_JobStruct_2_ControlStorage<TUserControl, TUserProcessor> {
        fields {
            pub HeaderAndProcessor: crate::UnityEngine::Audio::IRootOutputProcessorExtensions_JobStruct_1_Storage<TUserProcessor>,
            pub UserControl: TUserControl,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ExecuteJobFunction"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IRootOutputControlExtensions/JobStruct`2/ExecuteJobFunction", feature = "UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ExecuteJobFunction")]
    class IRootOutputControlExtensions_JobStruct_2_ExecuteJobFunction<TUserControl, TUserProcessor>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(storage: __il::ByRefMut<crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<TUserControl, TUserProcessor>>, additionalPtr: crate::System::IntPtr, additionalPtr2: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(storage: __il::ByRefMut<crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<TUserControl, TUserProcessor>>, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(storage: __il::ByRefMut<crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<TUserControl, TUserProcessor>>, additionalPtr: crate::System::IntPtr, additionalPtr2: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
