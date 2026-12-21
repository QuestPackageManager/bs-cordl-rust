use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+StateMachineAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "StateMachineAttribute", feature = "System+Runtime+CompilerServices+StateMachineAttribute")]
    class StateMachineAttribute: crate::System::Attribute {
        fields {
            pub _StateMachineType_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(stateMachineType: __il::Gc<crate::System::Type>);
            inst fn _ctor(stateMachineType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_StateMachineType() -> __il::Gc<crate::System::Type>;
        }
    }
}
