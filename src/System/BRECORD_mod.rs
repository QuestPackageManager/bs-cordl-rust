use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+BRECORD")]
cordl_type! {
    #[il2cpp("System", "BRECORD", feature = "System+BRECORD")]
    struct BRECORD {
        fields {
            pub pvRecord: crate::System::IntPtr,
            pub pRecInfo: crate::System::IntPtr,
        }
    }
}
