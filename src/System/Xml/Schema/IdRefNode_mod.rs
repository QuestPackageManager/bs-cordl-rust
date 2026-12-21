use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+IdRefNode")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "IdRefNode", feature = "System+Xml+Schema+IdRefNode")]
    class IdRefNode: __il::Il2CppObject {
        fields {
            pub Id: __il::Gc<__il::Il2CppString>,
            pub LineNo: i32,
            pub LinePos: i32,
            pub Next: __il::Gc<crate::System::Xml::Schema::IdRefNode>,
        }
        methods {
            ctor fn New(next: __il::Gc<crate::System::Xml::Schema::IdRefNode>, id: __il::Gc<__il::Il2CppString>, lineNo: i32, linePos: i32);
            inst fn _ctor(next: __il::Gc<crate::System::Xml::Schema::IdRefNode>, id: __il::Gc<__il::Il2CppString>, lineNo: i32, linePos: i32) = ".ctor";
        }
    }
}
