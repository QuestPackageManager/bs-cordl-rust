use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONString")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONString", feature = "OVRSimpleJSON+JSONString")]
    class JSONString: crate::OVRSimpleJSON::JSONNode {
        fields {
            pub m_Data: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(25) fn Clear();
            virtual(26) fn Clone() -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(32) fn GetEnumerator() -> crate::OVRSimpleJSON::JSONNode_Enumerator;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(aData: __il::Gc<__il::Il2CppString>);
            virtual(31) fn WriteToStringBuilder(aSB: __il::Gc<crate::System::Text::StringBuilder>, aIndent: i32, aIndentInc: i32, aMode: crate::OVRSimpleJSON::JSONTextMode);
            inst fn _ctor(aData: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(13) fn get_IsString() -> bool;
            virtual(4) fn get_Tag() -> crate::OVRSimpleJSON::JSONNodeType;
            virtual(9) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
