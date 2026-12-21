use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Specialized+CaseSensitiveStringDictionary")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "CaseSensitiveStringDictionary", feature = "System+Collections+Specialized+CaseSensitiveStringDictionary")]
    class CaseSensitiveStringDictionary: crate::System::Collections::Specialized::StringDictionary {
        methods {
            virtual(5) fn Add(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
