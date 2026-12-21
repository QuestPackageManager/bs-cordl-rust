use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+TupleElementNamesAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "TupleElementNamesAttribute", feature = "System+Runtime+CompilerServices+TupleElementNamesAttribute")]
    class TupleElementNamesAttribute: crate::System::Attribute {
        fields {
            pub _transformNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New(transformNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(transformNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
