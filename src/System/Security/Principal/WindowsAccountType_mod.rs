use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Principal+WindowsAccountType")]
cordl_type! {
    #[il2cpp("System.Security.Principal", "WindowsAccountType")]
    enum WindowsAccountType: i32 {
        Anonymous = 3i32,
        Guest = 1i32,
        Normal = 0i32,
        System = 2i32,
    }
}
