use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONObject")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONObject", feature = "OVRSimpleJSON+JSONObject")]
    class JSONObject: crate::OVRSimpleJSON::JSONNode {
        fields {
            pub m_Dict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OVRSimpleJSON::JSONNode>>>,
            pub _cordl_inline: bool,
        }
        methods {
            virtual(20) fn Add(aKey: __il::Gc<__il::Il2CppString>, aItem: __il::Gc<crate::OVRSimpleJSON::JSONNode>);
            virtual(25) fn Clear();
            virtual(26) fn Clone() -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            virtual(32) fn GetEnumerator() -> crate::OVRSimpleJSON::JSONNode_Enumerator;
            virtual(29) fn GetValueOrDefault(aKey: __il::Gc<__il::Il2CppString>, aDefault: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            virtual(28) fn HasKey(aKey: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            virtual(22) fn Remove_Il2CppString0(aKey: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "Remove";
            virtual(24) fn Remove_JSONNode2(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "Remove";
            virtual(23) fn Remove_i32_1(aIndex: i32) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "Remove";
            virtual(31) fn WriteToStringBuilder(aSB: __il::Gc<crate::System::Text::StringBuilder>, aIndent: i32, aIndentInc: i32, aMode: crate::OVRSimpleJSON::JSONTextMode);
            inst fn _ctor() = ".ctor";
            virtual(27) fn get_Children() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::OVRSimpleJSON::JSONNode>>>;
            virtual(11) fn get_Count() -> i32;
            virtual(18) fn get_Inline() -> bool;
            virtual(17) fn get_IsObject() -> bool;
            virtual(7) fn get_Item_Il2CppString0(aKey: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "get_Item";
            virtual(5) fn get_Item_i32_1(aIndex: i32) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "get_Item";
            virtual(4) fn get_Tag() -> crate::OVRSimpleJSON::JSONNodeType;
            virtual(19) fn set_Inline(value: bool);
            virtual(8) fn set_Item_Il2CppString0(aKey: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::OVRSimpleJSON::JSONNode>) = "set_Item";
            virtual(6) fn set_Item_i32_1(aIndex: i32, value: __il::Gc<crate::OVRSimpleJSON::JSONNode>) = "set_Item";
        }
    }
}
