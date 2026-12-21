use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableBinding")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableBinding", feature = "UnityEngine+Playables+PlayableBinding")]
    struct PlayableBinding {
        fields {
            pub m_StreamName: __il::Gc<__il::Il2CppString>,
            pub m_SourceObject: __il::Gc<crate::UnityEngine::Object>,
            pub m_SourceBindingType: __il::Gc<crate::System::Type>,
            pub m_CreateOutputMethod: __il::Gc<crate::UnityEngine::Playables::PlayableBinding_CreateOutputMethod>,
        }
        types {
            #[cfg(feature = "UnityEngine+Playables+PlayableBinding+CreateOutputMethod")]
            pub CreateOutputMethod = crate::UnityEngine::Playables::PlayableBinding_CreateOutputMethod;
        }
        methods {
            static fn CreateInternal(name: __il::Gc<__il::Il2CppString>, sourceObject: __il::Gc<crate::UnityEngine::Object>, sourceType: __il::Gc<crate::System::Type>, createFunction: __il::Gc<crate::UnityEngine::Playables::PlayableBinding_CreateOutputMethod>) -> crate::UnityEngine::Playables::PlayableBinding;
            inst fn CreateOutput(graph: crate::UnityEngine::Playables::PlayableGraph) -> crate::UnityEngine::Playables::PlayableOutput;
            inst fn get_sourceObject() -> __il::Gc<crate::UnityEngine::Object>;
            inst fn get_streamName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableBinding+CreateOutputMethod")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableBinding/CreateOutputMethod", feature = "UnityEngine+Playables+PlayableBinding+CreateOutputMethod")]
    class PlayableBinding_CreateOutputMethod: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(graph: crate::UnityEngine::Playables::PlayableGraph, name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Playables::PlayableOutput;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
