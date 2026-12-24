use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ModifierSpec")]
cordl_type! {
    #[il2cpp("System", "ModifierSpec", feature = "System+ModifierSpec")]
    interface ModifierSpec, contract = ModifierSpec_Methods {
        methods {
            virtual(1) fn Append(sb: __il::Gc<crate::System::Text::StringBuilder>) -> __il::Gc<crate::System::Text::StringBuilder>;
            virtual(0) fn Resolve(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
        }
    }
}
