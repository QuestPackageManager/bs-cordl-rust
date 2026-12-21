use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+PropertyChangedEventArgs")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "PropertyChangedEventArgs", feature = "System+ComponentModel+PropertyChangedEventArgs")]
    class PropertyChangedEventArgs: crate::System::EventArgs {
        fields {
            pub _propertyName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(propertyName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(propertyName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
