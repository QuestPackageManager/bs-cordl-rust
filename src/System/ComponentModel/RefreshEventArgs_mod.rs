use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+RefreshEventArgs")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "RefreshEventArgs", feature = "System+ComponentModel+RefreshEventArgs")]
    class RefreshEventArgs: crate::System::EventArgs {
        fields {
            pub _TypeChanged_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(typeChanged: __il::Gc<crate::System::Type>);
            inst fn _ctor(typeChanged: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
