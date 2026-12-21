use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+OSSpecificSynchronizationContext")]
cordl_type! {
    #[il2cpp("System.Threading", "OSSpecificSynchronizationContext", feature = "System+Threading+OSSpecificSynchronizationContext")]
    class OSSpecificSynchronizationContext: crate::System::Threading::SynchronizationContext {
        fields {
            pub m_OSSynchronizationContext: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Threading+OSSpecificSynchronizationContext+InvocationContext")]
            pub InvocationContext = crate::System::Threading::OSSpecificSynchronizationContext_InvocationContext;
            #[cfg(feature = "System+Threading+OSSpecificSynchronizationContext+InvocationEntryDelegate")]
            pub InvocationEntryDelegate = crate::System::Threading::OSSpecificSynchronizationContext_InvocationEntryDelegate;
        }
        methods {
            virtual(9) fn CreateCopy() -> __il::Gc<crate::System::Threading::SynchronizationContext>;
            static fn Get() -> __il::Gc<crate::System::Threading::OSSpecificSynchronizationContext>;
            static fn GetOSContext() -> __il::Gc<__il::Il2CppObject>;
            static fn InvocationEntry(arg: crate::System::IntPtr);
            ctor fn New(osContext: __il::Gc<__il::Il2CppObject>);
            virtual(5) fn Post(d: __il::Gc<crate::System::Threading::SendOrPostCallback>, state: __il::Gc<__il::Il2CppObject>);
            static fn PostInternal(osSynchronizationContext: __il::Gc<__il::Il2CppObject>, callback: crate::System::IntPtr, arg: crate::System::IntPtr);
            virtual(4) fn Send(d: __il::Gc<crate::System::Threading::SendOrPostCallback>, state: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(osContext: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+OSSpecificSynchronizationContext+InvocationContext")]
cordl_type! {
    #[il2cpp("System.Threading", "OSSpecificSynchronizationContext/InvocationContext", feature = "System+Threading+OSSpecificSynchronizationContext+InvocationContext")]
    class OSSpecificSynchronizationContext_InvocationContext: __il::Il2CppObject {
        fields {
            pub m_Delegate: __il::Gc<crate::System::Threading::SendOrPostCallback>,
            pub m_State: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Invoke();
            ctor fn New(d: __il::Gc<crate::System::Threading::SendOrPostCallback>, state: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(d: __il::Gc<crate::System::Threading::SendOrPostCallback>, state: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Threading+OSSpecificSynchronizationContext+InvocationEntryDelegate"
)]
cordl_type! {
    #[il2cpp("System.Threading", "OSSpecificSynchronizationContext/InvocationEntryDelegate", feature = "System+Threading+OSSpecificSynchronizationContext+InvocationEntryDelegate")]
    class OSSpecificSynchronizationContext_InvocationEntryDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(arg: crate::System::IntPtr);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
