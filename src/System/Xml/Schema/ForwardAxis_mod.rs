use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+ForwardAxis")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "ForwardAxis", feature = "System+Xml+Schema+ForwardAxis")]
    class ForwardAxis: __il::Il2CppObject {
        fields {
            pub _topNode: __il::Gc<crate::System::Xml::Schema::DoubleLinkAxis>,
            pub _rootNode: __il::Gc<crate::System::Xml::Schema::DoubleLinkAxis>,
            pub _isAttribute: bool,
            pub _isDss: bool,
            pub _isSelfAxis: bool,
        }
        methods {
            ctor fn New(axis: __il::Gc<crate::System::Xml::Schema::DoubleLinkAxis>, isdesorself: bool);
            inst fn _ctor(axis: __il::Gc<crate::System::Xml::Schema::DoubleLinkAxis>, isdesorself: bool) = ".ctor";
            inst fn get_IsAttribute() -> bool;
            inst fn get_IsDss() -> bool;
            inst fn get_IsSelfAxis() -> bool;
            inst fn get_RootNode() -> __il::Gc<crate::System::Xml::Schema::DoubleLinkAxis>;
            inst fn get_TopNode() -> __il::Gc<crate::System::Xml::Schema::DoubleLinkAxis>;
        }
    }
}
