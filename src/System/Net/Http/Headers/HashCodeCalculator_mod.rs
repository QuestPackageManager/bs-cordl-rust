use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+HashCodeCalculator")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "HashCodeCalculator", feature = "System+Net+Http+Headers+HashCodeCalculator")]
    class HashCodeCalculator: __il::Il2CppObject {
        methods {
            static fn Calculate<T>(list: __il::Gc<crate::System::Collections::Generic::ICollection_1<T>>) -> i32;
        }
    }
}
