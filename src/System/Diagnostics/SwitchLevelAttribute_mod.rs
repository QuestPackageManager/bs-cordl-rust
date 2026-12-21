use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+SwitchLevelAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "SwitchLevelAttribute", feature = "System+Diagnostics+SwitchLevelAttribute")]
    class SwitchLevelAttribute: crate::System::Attribute {
        fields {
            pub _cordl_type: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(switchLevelType: __il::Gc<crate::System::Type>);
            inst fn _ctor(switchLevelType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn set_SwitchLevelType(value: __il::Gc<crate::System::Type>);
        }
    }
}
