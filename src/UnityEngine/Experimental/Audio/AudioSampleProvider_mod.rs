use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Audio+AudioSampleProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Audio", "AudioSampleProvider", feature = "UnityEngine+Experimental+Audio+AudioSampleProvider")]
    class AudioSampleProvider: __il::Il2CppObject {
        fields {
            pub sampleFramesAvailable: __il::Gc<crate::UnityEngine::Experimental::Audio::AudioSampleProvider_SampleFramesHandler>,
            pub sampleFramesOverflow: __il::Gc<crate::UnityEngine::Experimental::Audio::AudioSampleProvider_SampleFramesHandler>,
        }
        types {
            #[cfg(feature = "UnityEngine+Experimental+Audio+AudioSampleProvider+SampleFramesHandler")]
            pub SampleFramesHandler = crate::UnityEngine::Experimental::Audio::AudioSampleProvider_SampleFramesHandler;
        }
        methods {
            inst fn InvokeSampleFramesAvailable(sampleFrameCount: i32);
            inst fn InvokeSampleFramesOverflow(droppedSampleFrameCount: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Experimental+Audio+AudioSampleProvider+SampleFramesHandler"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Audio", "AudioSampleProvider/SampleFramesHandler", feature = "UnityEngine+Experimental+Audio+AudioSampleProvider+SampleFramesHandler")]
    class AudioSampleProvider_SampleFramesHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(provider: __il::Gc<crate::UnityEngine::Experimental::Audio::AudioSampleProvider>, sampleFrameCount: u32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
