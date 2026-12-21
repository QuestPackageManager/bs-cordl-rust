use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+LockHolder")]
cordl_type! {
    #[il2cpp("System.Threading", "LockHolder", feature = "System+Threading+LockHolder")]
    struct LockHolder {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _lock: __il::Gc<crate::System::Threading::Lock>,
        }
        methods {
            inst fn Dispose();
            static fn Hold(l: __il::Gc<crate::System::Threading::Lock>) -> crate::System::Threading::LockHolder;
        }
    }
}
