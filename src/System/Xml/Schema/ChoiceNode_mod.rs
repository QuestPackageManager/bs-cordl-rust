use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+ChoiceNode")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "ChoiceNode", feature = "System+Xml+Schema+ChoiceNode")]
    class ChoiceNode: crate::System::Xml::Schema::InteriorNode {
        methods {
            static fn ConstructChildPos(child: __il::Gc<crate::System::Xml::Schema::SyntaxTreeNode>, firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>, lastpos: __il::Gc<crate::System::Xml::Schema::BitSet>, followpos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>);
            virtual(5) fn ConstructPos(firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>, lastpos: __il::Gc<crate::System::Xml::Schema::BitSet>, followpos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>);
            virtual(4) fn ExpandTree(parent: __il::Gc<crate::System::Xml::Schema::InteriorNode>, symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>, positions: __il::Gc<crate::System::Xml::Schema::Positions>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_IsNullable() -> bool;
        }
    }
}
