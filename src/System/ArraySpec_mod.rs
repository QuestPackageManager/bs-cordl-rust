use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ArraySpec")]
cordl_type! {
    #[il2cpp("System", "ArraySpec", feature = "System+ArraySpec")]
    class ArraySpec: __il::Il2CppObject {
        implements {
            crate::System::ModifierSpec,
        }
        fields {
            pub dimensions: i32,
            pub bound: bool,
        }
        methods {
            inst fn Append(sb: __il::Gc<crate::System::Text::StringBuilder>) -> __il::Gc<crate::System::Text::StringBuilder>;
            ctor fn New(dimensions: i32, bound: bool);
            inst fn Resolve(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(dimensions: i32, bound: bool) = ".ctor";
        }
    }
}
