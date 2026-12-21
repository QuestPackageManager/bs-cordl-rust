use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaCompilationSettings")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaCompilationSettings", feature = "System+Xml+Schema+XmlSchemaCompilationSettings")]
    class XmlSchemaCompilationSettings: __il::Il2CppObject {
        fields {
            pub enableUpaCheck: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_EnableUpaCheck() -> bool;
        }
    }
}
