use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+PointerSpec")]
cordl_type! {
    #[il2cpp("System", "PointerSpec", feature = "System+PointerSpec")]
    class PointerSpec: __il::Il2CppObject {
        implements {
            crate::System::ModifierSpec,
        }
        fields {
            pub pointer_level: i32,
        }
        methods {
            inst fn Append(sb: __il::Gc<crate::System::Text::StringBuilder>) -> __il::Gc<crate::System::Text::StringBuilder>;
            ctor fn New(pointer_level: i32);
            inst fn Resolve(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(pointer_level: i32) = ".ctor";
        }
    }
}
