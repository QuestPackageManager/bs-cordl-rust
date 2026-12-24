use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ICloseEx")]
cordl_type! {
    #[il2cpp("System.Net", "ICloseEx", feature = "System+Net+ICloseEx")]
    interface ICloseEx, contract = ICloseEx_Methods {
        methods {
            virtual(0) fn CloseEx(closeState: crate::System::Net::CloseExState);
        }
    }
}
