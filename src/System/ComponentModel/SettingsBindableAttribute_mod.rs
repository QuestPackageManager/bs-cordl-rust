use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+SettingsBindableAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "SettingsBindableAttribute", feature = "System+ComponentModel+SettingsBindableAttribute")]
    class SettingsBindableAttribute: crate::System::Attribute {
        fields {
            pub _Bindable_k__BackingField: bool,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(bindable: bool);
            inst fn _ctor(bindable: bool) = ".ctor";
            inst fn get_Bindable() -> bool;
        }
    }
}
