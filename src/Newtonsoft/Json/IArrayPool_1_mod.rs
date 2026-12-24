use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+IArrayPool_1")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "IArrayPool`1", feature = "Newtonsoft+Json+IArrayPool_1")]
    interface IArrayPool_1<T>, contract = IArrayPool_1_Methods {
        methods {
            virtual(0) fn Rent(minimumLength: i32) -> __il::Gc<__il::Il2CppArray<T>>;
            virtual(1) fn Return(array: __il::Gc<__il::Il2CppArray<T>>);
        }
    }
}
