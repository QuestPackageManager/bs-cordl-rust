use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+InternalThread")]
cordl_type! {
    #[il2cpp("System.Threading", "InternalThread", feature = "System+Threading+InternalThread")]
    class InternalThread: crate::System::Runtime::ConstrainedExecution::CriticalFinalizerObject {
        fields {
            pub lock_thread_id: i32,
            pub handle: crate::System::IntPtr,
            pub native_handle: crate::System::IntPtr,
            pub name_chars: crate::System::IntPtr,
            pub name_free: i32,
            pub name_length: i32,
            pub state: crate::System::Threading::ThreadState,
            pub abort_exc: __il::Gc<__il::Il2CppObject>,
            pub abort_state_handle: i32,
            pub thread_id: i64,
            pub debugger_thread: crate::System::IntPtr,
            pub static_data: crate::System::UIntPtr,
            pub runtime_thread_info: crate::System::IntPtr,
            pub current_appcontext: __il::Gc<__il::Il2CppObject>,
            pub root_domain_thread: __il::Gc<__il::Il2CppObject>,
            pub _serialized_principal: __il::Gc<__il::Il2CppArray<u8>>,
            pub _serialized_principal_version: i32,
            pub appdomain_refs: crate::System::IntPtr,
            pub interruption_requested: i32,
            pub longlived: crate::System::IntPtr,
            pub threadpool_thread: bool,
            pub thread_interrupt_requested: bool,
            pub stack_size: i32,
            pub apartment_state: u8,
            pub critical_region_level: i32,
            pub managed_id: i32,
            pub small_id: i32,
            pub manage_callback: crate::System::IntPtr,
            pub flags: crate::System::IntPtr,
            pub thread_pinning_ref: crate::System::IntPtr,
            pub abort_protected_block_count: crate::System::IntPtr,
            pub priority: i32,
            pub owned_mutex: crate::System::IntPtr,
            pub suspended_event: crate::System::IntPtr,
            pub self_suspended: i32,
            pub thread_state: crate::System::IntPtr,
            pub netcore0: crate::System::IntPtr,
            pub netcore1: crate::System::IntPtr,
            pub netcore2: crate::System::IntPtr,
            pub last: crate::System::IntPtr,
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn Thread_free_internal();
            inst fn _ctor() = ".ctor";
        }
    }
}
