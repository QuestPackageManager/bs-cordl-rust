use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+Design+IDesigner")]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design", "IDesigner", feature = "System+ComponentModel+Design+IDesigner")]
    interface IDesigner {
        implements {
            crate::System::IDisposable,
        }
    }
}
