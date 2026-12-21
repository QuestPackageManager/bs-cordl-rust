use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+AxisElement")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "AxisElement", feature = "System+Xml+Schema+AxisElement")]
    class AxisElement: __il::Il2CppObject {
        fields {
            pub curNode: __il::Gc<crate::System::Xml::Schema::DoubleLinkAxis>,
            pub rootDepth: i32,
            pub curDepth: i32,
            pub isMatch: bool,
        }
        methods {
            inst fn MoveToChild(name: __il::Gc<__il::Il2CppString>, URN: __il::Gc<__il::Il2CppString>, depth: i32, parent: __il::Gc<crate::System::Xml::Schema::ForwardAxis>) -> bool;
            inst fn MoveToParent(depth: i32, parent: __il::Gc<crate::System::Xml::Schema::ForwardAxis>);
            ctor fn New(node: __il::Gc<crate::System::Xml::Schema::DoubleLinkAxis>, depth: i32);
            inst fn SetDepth(depth: i32);
            inst fn _ctor(node: __il::Gc<crate::System::Xml::Schema::DoubleLinkAxis>, depth: i32) = ".ctor";
            inst fn get_CurNode() -> __il::Gc<crate::System::Xml::Schema::DoubleLinkAxis>;
        }
    }
}
