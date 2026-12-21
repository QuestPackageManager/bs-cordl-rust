use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ValidationUtil")]
cordl_type! {
    #[il2cpp("Zenject", "ValidationUtil", feature = "Zenject+ValidationUtil")]
    class ValidationUtil: __il::Il2CppObject {
        methods {
            static fn CreateDefaultArgs(argTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>;
        }
    }
}
