use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+IntegratedSubsystem")]
cordl_type! {
    #[il2cpp("UnityEngine", "IntegratedSubsystem", feature = "UnityEngine+IntegratedSubsystem")]
    class IntegratedSubsystem: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ISubsystem,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_SubsystemDescriptor: __il::Gc<crate::UnityEngine::ISubsystemDescriptor>,
        }
        types {
            #[cfg(feature = "UnityEngine+IntegratedSubsystem+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::IntegratedSubsystem_BindingsMarshaller;
        }
        methods {
            inst fn Destroy();
            inst fn IsRunning() -> bool;
            static fn IsRunning_Injected(_unity_self: crate::System::IntPtr) -> bool;
            ctor fn New();
            inst fn SetHandle(subsystem: __il::Gc<crate::UnityEngine::IntegratedSubsystem>);
            static fn SetHandle_Injected(_unity_self: crate::System::IntPtr, subsystem: __il::Gc<crate::UnityEngine::IntegratedSubsystem>);
            inst fn Start();
            static fn Start_Injected(_unity_self: crate::System::IntPtr);
            inst fn Stop();
            static fn Stop_Injected(_unity_self: crate::System::IntPtr);
            inst fn _ctor() = ".ctor";
            inst fn get_running() -> bool;
            inst fn get_valid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+IntegratedSubsystem+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "IntegratedSubsystem/BindingsMarshaller", feature = "UnityEngine+IntegratedSubsystem+BindingsMarshaller")]
    class IntegratedSubsystem_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(integratedSubsystem: __il::Gc<crate::UnityEngine::IntegratedSubsystem>) -> crate::System::IntPtr;
        }
    }
}
