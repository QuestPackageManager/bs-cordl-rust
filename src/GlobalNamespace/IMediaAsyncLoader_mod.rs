use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMediaAsyncLoader")]
cordl_type! {
    #[il2cpp("", "IMediaAsyncLoader", feature = "IMediaAsyncLoader")]
    interface IMediaAsyncLoader, contract = IMediaAsyncLoader_Methods {
        methods {
            virtual(0) fn LoadAudioClipFromFilePathAsync(filePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>>;
        }
    }
}
