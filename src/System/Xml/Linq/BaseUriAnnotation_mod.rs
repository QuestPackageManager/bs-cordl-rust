use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+BaseUriAnnotation")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "BaseUriAnnotation", feature = "System+Xml+Linq+BaseUriAnnotation")]
    class BaseUriAnnotation: __il::Il2CppObject {
        fields {
            pub baseUri: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(baseUri: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(baseUri: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
