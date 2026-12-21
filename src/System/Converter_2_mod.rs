use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Converter_2")]
cordl_type! {
    #[il2cpp("System", "Converter`2", feature = "System+Converter_2")]
    class Converter_2<TInput, TOutput>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(input: TInput) -> TOutput;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
