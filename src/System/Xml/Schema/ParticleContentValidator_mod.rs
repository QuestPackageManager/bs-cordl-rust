use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+ParticleContentValidator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "ParticleContentValidator", feature = "System+Xml+Schema+ParticleContentValidator")]
    class ParticleContentValidator: crate::System::Xml::Schema::ContentValidator {
        fields {
            pub symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>,
            pub positions: __il::Gc<crate::System::Xml::Schema::Positions>,
            pub stack: __il::Gc<crate::System::Collections::Stack>,
            pub contentNode: __il::Gc<crate::System::Xml::Schema::SyntaxTreeNode>,
            pub isPartial: bool,
            pub minMaxNodesCount: i32,
            pub enableUpaCheck: bool,
        }
        methods {
            inst fn AddChoice();
            inst fn AddLeafNode(node: __il::Gc<crate::System::Xml::Schema::SyntaxTreeNode>);
            inst fn AddLeafRange(min: crate::System::Decimal, max: crate::System::Decimal);
            inst fn AddName(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, particle: __il::Gc<__il::Il2CppObject>);
            inst fn AddNamespaceList(namespaceList: __il::Gc<crate::System::Xml::Schema::NamespaceList>, particle: __il::Gc<__il::Il2CppObject>);
            inst fn AddPlus();
            inst fn AddQMark();
            inst fn AddSequence();
            inst fn AddStar();
            inst fn BuildTransitionTable(firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>, followpos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>, endMarkerPos: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i32>>>>;
            inst fn CalculateTotalFollowposForRangeNodes(firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>, followpos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>, posWithRangeTerminals: __il::ByRefMut<__il::Gc<crate::System::Xml::Schema::BitSet>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>;
            inst fn CheckCMUPAWithLeafRangeNodes(curpos: __il::Gc<crate::System::Xml::Schema::BitSet>);
            inst fn CheckUniqueParticleAttribution_BitSet1(curpos: __il::Gc<crate::System::Xml::Schema::BitSet>) = "CheckUniqueParticleAttribution";
            inst fn CheckUniqueParticleAttribution_Il2CppArray0(firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>, followpos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>) = "CheckUniqueParticleAttribution";
            inst fn CloseGroup();
            inst fn Closure(node: __il::Gc<crate::System::Xml::Schema::InteriorNode>);
            virtual(7) fn CompleteValidation(context: __il::Gc<crate::System::Xml::Schema::ValidationState>) -> bool;
            inst fn Exists(name: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool;
            inst fn Finish(useDFA: bool) -> __il::Gc<crate::System::Xml::Schema::ContentValidator>;
            inst fn GetApplicableMinMaxFollowPos(curpos: __il::Gc<crate::System::Xml::Schema::BitSet>, posWithRangeTerminals: __il::Gc<crate::System::Xml::Schema::BitSet>, minmaxFollowPos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>) -> __il::Gc<crate::System::Xml::Schema::BitSet>;
            virtual(5) fn InitValidation(context: __il::Gc<crate::System::Xml::Schema::ValidationState>);
            ctor fn New_XmlSchemaContentType0(contentType: crate::System::Xml::Schema::XmlSchemaContentType);
            ctor fn New__cordl_bool1(contentType: crate::System::Xml::Schema::XmlSchemaContentType, enableUpaCheck: bool);
            inst fn OpenGroup();
            inst fn Start();
            virtual(6) fn ValidateElement(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, context: __il::Gc<crate::System::Xml::Schema::ValidationState>, errorCode: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor_XmlSchemaContentType0(contentType: crate::System::Xml::Schema::XmlSchemaContentType) = ".ctor";
            inst fn _ctor__cordl_bool1(contentType: crate::System::Xml::Schema::XmlSchemaContentType, enableUpaCheck: bool) = ".ctor";
        }
    }
}
