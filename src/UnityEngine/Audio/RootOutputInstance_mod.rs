use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+RootOutputInstance")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "RootOutputInstance", feature = "UnityEngine+Audio+RootOutputInstance")]
    struct RootOutputInstance {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Audio::RootOutputInstance>,
        }
        fields {
            pub m_ProcessorInstance: crate::UnityEngine::Audio::ProcessorInstance,
        }
        types {
            #[cfg(feature = "UnityEngine+Audio+RootOutputInstance+IControl_1")]
            IControl_1<TRealtime> = crate::UnityEngine::Audio::RootOutputInstance_IControl_1<TRealtime>;
            #[cfg(feature = "UnityEngine+Audio+RootOutputInstance+IProcessor")]
            IProcessor = crate::UnityEngine::Audio::RootOutputInstance_IProcessor;
            #[cfg(feature = "UnityEngine+Audio+RootOutputInstance+IRealtime")]
            IRealtime = crate::UnityEngine::Audio::RootOutputInstance_IRealtime;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RootOutputInstance0(other: crate::UnityEngine::Audio::RootOutputInstance) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(header: __il::Gc<__il::Il2CppObject>) = ".ctor";
            static fn op_Equality(a: crate::UnityEngine::Audio::RootOutputInstance, b: crate::UnityEngine::Audio::RootOutputInstance) -> bool;
            static fn op_Implicit(root: __il::ByRef<crate::UnityEngine::Audio::RootOutputInstance>) -> crate::UnityEngine::Audio::ProcessorInstance;
            static fn op_Inequality(a: crate::UnityEngine::Audio::RootOutputInstance, b: crate::UnityEngine::Audio::RootOutputInstance) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+RootOutputInstance+IControl_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "RootOutputInstance/IControl`1", feature = "UnityEngine+Audio+RootOutputInstance+IControl_1")]
    interface RootOutputInstance_IControl_1<TRealtime>, contract = RootOutputInstance_IControl_1_Methods {
        implements {
            crate::UnityEngine::Audio::ProcessorInstance_IControl_1<TRealtime>,
        }
        methods {
            virtual(0) fn Configure(context: crate::UnityEngine::Audio::ControlContext, realtime: __il::ByRefMut<TRealtime>, format: __il::ByRef<crate::UnityEngine::Audio::AudioFormat>) -> crate::Unity::Jobs::JobHandle;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+RootOutputInstance+IProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "RootOutputInstance/IProcessor", feature = "UnityEngine+Audio+RootOutputInstance+IProcessor")]
    interface RootOutputInstance_IProcessor, contract = RootOutputInstance_IProcessor_Methods {}
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+RootOutputInstance+IRealtime")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "RootOutputInstance/IRealtime", feature = "UnityEngine+Audio+RootOutputInstance+IRealtime")]
    interface RootOutputInstance_IRealtime, contract = RootOutputInstance_IRealtime_Methods {
        implements {
            crate::UnityEngine::Audio::ProcessorInstance_IRealtime,
        }
        methods {
            virtual(0) fn EarlyProcessing(context: __il::ByRef<crate::UnityEngine::Audio::RealtimeContext>, pipe: crate::UnityEngine::Audio::ProcessorInstance_Pipe) -> crate::Unity::Jobs::JobHandle;
            virtual(2) fn EndProcessing(context: __il::ByRef<crate::UnityEngine::Audio::RealtimeContext>, pipe: crate::UnityEngine::Audio::ProcessorInstance_Pipe, output: crate::UnityEngine::Audio::ChannelBuffer);
            virtual(1) fn Process(context: __il::ByRef<crate::UnityEngine::Audio::RealtimeContext>, pipe: crate::UnityEngine::Audio::ProcessorInstance_Pipe, input: crate::Unity::Jobs::JobHandle);
            virtual(3) fn RemovedFromProcessing();
        }
    }
}
