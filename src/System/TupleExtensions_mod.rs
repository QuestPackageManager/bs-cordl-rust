use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TupleExtensions")]
cordl_type! {
    #[il2cpp("System", "TupleExtensions", feature = "System+TupleExtensions")]
    class TupleExtensions: __il::Il2CppObject {
        methods {
            static fn Deconstruct<T1, T2>(value: __il::Gc<crate::System::Tuple_2<T1, T2>>, item1: __il::ByRefMut<T1>, item2: __il::ByRefMut<T2>);
        }
    }
}
