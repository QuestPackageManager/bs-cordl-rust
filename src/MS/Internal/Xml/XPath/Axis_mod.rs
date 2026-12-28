use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+Axis")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "Axis", feature = "MS+Internal+Xml+XPath+Axis")]
    class Axis: crate::MS::Internal::Xml::XPath::AstNode {
        fields {
            pub _axisType: crate::MS::Internal::Xml::XPath::Axis_AxisType,
            pub _input: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>,
            pub _prefix: __il::Gc<__il::Il2CppString>,
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _nodeType: crate::System::Xml::XPath::XPathNodeType,
            pub abbrAxis: bool,
            pub _urn: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "MS+Internal+Xml+XPath+Axis+AxisType")]
            pub AxisType = crate::MS::Internal::Xml::XPath::Axis_AxisType;
        }
        methods {
            ctor fn New_Axis_AxisType_AstNode1(axisType: crate::MS::Internal::Xml::XPath::Axis_AxisType, input: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>);
            ctor fn New_Il2CppString_Il2CppString_XPathNodeType0(axisType: crate::MS::Internal::Xml::XPath::Axis_AxisType, input: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>, prefix: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, nodetype: crate::System::Xml::XPath::XPathNodeType);
            inst fn _ctor_Axis_AxisType_AstNode1(axisType: crate::MS::Internal::Xml::XPath::Axis_AxisType, input: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_XPathNodeType0(axisType: crate::MS::Internal::Xml::XPath::Axis_AxisType, input: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>, prefix: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, nodetype: crate::System::Xml::XPath::XPathNodeType) = ".ctor";
            inst fn get_AbbrAxis() -> bool;
            inst fn get_Input() -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NodeType() -> crate::System::Xml::XPath::XPathNodeType;
            inst fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ReturnType() -> crate::System::Xml::XPath::XPathResultType;
            virtual(4) fn get_Type() -> crate::MS::Internal::Xml::XPath::AstNode_AstType;
            inst fn get_TypeOfAxis() -> crate::MS::Internal::Xml::XPath::Axis_AxisType;
            inst fn get_Urn() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Input(value: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>);
            inst fn set_Urn(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+Axis+AxisType")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "Axis/AxisType")]
    enum Axis_AxisType: i32 {
        Ancestor = 0i32,
        AncestorOrSelf = 1i32,
        Attribute = 2i32,
        Child = 3i32,
        Descendant = 4i32,
        DescendantOrSelf = 5i32,
        Following = 6i32,
        FollowingSibling = 7i32,
        Namespace = 8i32,
        Parent = 9i32,
        Preceding = 10i32,
        PrecedingSibling = 11i32,
        _cordl_Self = 12i32 => "Self",
        None = 13i32,
    }
}
