use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+InteriorNode")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "InteriorNode", feature = "System+Xml+Schema+InteriorNode")]
    class InteriorNode: crate::System::Xml::Schema::SyntaxTreeNode, contract = InteriorNode_Methods {
        fields {
            pub leftChild: __il::Gc<crate::System::Xml::Schema::SyntaxTreeNode>,
            pub rightChild: __il::Gc<crate::System::Xml::Schema::SyntaxTreeNode>,
        }
        methods {
            virtual(4) fn ExpandTree(parent: __il::Gc<crate::System::Xml::Schema::InteriorNode>, symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>, positions: __il::Gc<crate::System::Xml::Schema::Positions>);
            inst fn ExpandTreeNoRecursive(parent: __il::Gc<crate::System::Xml::Schema::InteriorNode>, symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>, positions: __il::Gc<crate::System::Xml::Schema::Positions>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_LeftChild() -> __il::Gc<crate::System::Xml::Schema::SyntaxTreeNode>;
            inst fn get_RightChild() -> __il::Gc<crate::System::Xml::Schema::SyntaxTreeNode>;
            inst fn set_LeftChild(value: __il::Gc<crate::System::Xml::Schema::SyntaxTreeNode>);
            inst fn set_RightChild(value: __il::Gc<crate::System::Xml::Schema::SyntaxTreeNode>);
        }
    }
}
