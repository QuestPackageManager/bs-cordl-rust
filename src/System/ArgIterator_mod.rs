use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ArgIterator")]
cordl_type! {
    #[il2cpp("System", "ArgIterator", feature = "System+ArgIterator")]
    struct ArgIterator {
        fields {
            pub sig: crate::System::IntPtr,
            pub args: crate::System::IntPtr,
            pub next_arg: i32,
            pub num_args: i32,
        }
        methods {
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
        }
    }
}
