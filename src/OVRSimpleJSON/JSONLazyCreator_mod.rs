use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONLazyCreator")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONLazyCreator", feature = "OVRSimpleJSON+JSONLazyCreator")]
    class JSONLazyCreator: crate::OVRSimpleJSON::JSONNode {
        fields {
            pub m_Node: __il::Gc<crate::OVRSimpleJSON::JSONNode>,
            pub m_Key: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(20) fn Add_Il2CppString_JSONNode1(aKey: __il::Gc<__il::Il2CppString>, aItem: __il::Gc<crate::OVRSimpleJSON::JSONNode>) = "Add";
            virtual(21) fn Add_JSONNode0(aItem: __il::Gc<crate::OVRSimpleJSON::JSONNode>) = "Add";
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(32) fn GetEnumerator() -> crate::OVRSimpleJSON::JSONNode_Enumerator;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_Il2CppString1(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>, aKey: __il::Gc<__il::Il2CppString>);
            ctor fn New_JSONNode0(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>);
            inst fn Set<T>(aVal: T) -> T;
            virtual(31) fn WriteToStringBuilder(aSB: __il::Gc<crate::System::Text::StringBuilder>, aIndent: i32, aIndentInc: i32, aMode: crate::OVRSimpleJSON::JSONTextMode);
            inst fn _ctor_Il2CppString1(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>, aKey: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_JSONNode0(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>) = ".ctor";
            virtual(45) fn get_AsArray() -> __il::Gc<crate::OVRSimpleJSON::JSONArray>;
            virtual(39) fn get_AsBool() -> bool;
            virtual(33) fn get_AsDouble() -> f64;
            virtual(37) fn get_AsFloat() -> f32;
            virtual(35) fn get_AsInt() -> i32;
            virtual(41) fn get_AsLong() -> i64;
            virtual(46) fn get_AsObject() -> __il::Gc<crate::OVRSimpleJSON::JSONObject>;
            virtual(43) fn get_AsULong() -> u64;
            virtual(7) fn get_Item_Il2CppString1(aKey: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "get_Item";
            virtual(5) fn get_Item_i32_0(aIndex: i32) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "get_Item";
            virtual(4) fn get_Tag() -> crate::OVRSimpleJSON::JSONNodeType;
            static fn op_Equality(a: __il::Gc<crate::OVRSimpleJSON::JSONLazyCreator>, b: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn op_Inequality(a: __il::Gc<crate::OVRSimpleJSON::JSONLazyCreator>, b: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(40) fn set_AsBool(value: bool);
            virtual(34) fn set_AsDouble(value: f64);
            virtual(38) fn set_AsFloat(value: f32);
            virtual(36) fn set_AsInt(value: i32);
            virtual(42) fn set_AsLong(value: i64);
            virtual(44) fn set_AsULong(value: u64);
            virtual(8) fn set_Item_Il2CppString1(aKey: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::OVRSimpleJSON::JSONNode>) = "set_Item";
            virtual(6) fn set_Item_i32_0(aIndex: i32, value: __il::Gc<crate::OVRSimpleJSON::JSONNode>) = "set_Item";
        }
    }
}
