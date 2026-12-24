use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONNode")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONNode", feature = "OVRSimpleJSON+JSONNode")]
    class JSONNode: __il::Il2CppObject, contract = JSONNode_Methods {
        types {
            #[cfg(feature = "OVRSimpleJSON+JSONNode+Enumerator")]
            pub Enumerator = crate::OVRSimpleJSON::JSONNode_Enumerator;
            #[cfg(feature = "OVRSimpleJSON+JSONNode+KeyEnumerator")]
            pub KeyEnumerator = crate::OVRSimpleJSON::JSONNode_KeyEnumerator;
            #[cfg(feature = "OVRSimpleJSON+JSONNode+LinqEnumerator")]
            pub LinqEnumerator = crate::OVRSimpleJSON::JSONNode_LinqEnumerator;
            #[cfg(feature = "OVRSimpleJSON+JSONNode+ValueEnumerator")]
            pub ValueEnumerator = crate::OVRSimpleJSON::JSONNode_ValueEnumerator;
        }
        methods {
            virtual(20) fn Add_Il2CppString_JSONNode0(aKey: __il::Gc<__il::Il2CppString>, aItem: __il::Gc<crate::OVRSimpleJSON::JSONNode>) = "Add";
            virtual(21) fn Add_JSONNode1(aItem: __il::Gc<crate::OVRSimpleJSON::JSONNode>) = "Add";
            virtual(25) fn Clear();
            virtual(26) fn Clone() -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn Escape(aText: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetContainer(aType: crate::OVRSimpleJSON::JSONContainerType) -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            abstract(32) fn GetEnumerator() -> crate::OVRSimpleJSON::JSONNode_Enumerator;
            virtual(2) fn GetHashCode() -> i32;
            virtual(29) fn GetValueOrDefault(aKey: __il::Gc<__il::Il2CppString>, aDefault: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            virtual(28) fn HasKey(aKey: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            static fn Parse(aJSON: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            static fn ParseElement(token: __il::Gc<__il::Il2CppString>, quoted: bool) -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            inst fn ReadColor_1() -> crate::UnityEngine::Color = "ReadColor";
            inst fn ReadColor_Color0(aDefault: crate::UnityEngine::Color) -> crate::UnityEngine::Color = "ReadColor";
            inst fn ReadMatrix() -> crate::UnityEngine::Matrix4x4;
            inst fn ReadQuaternion_1() -> crate::UnityEngine::Quaternion = "ReadQuaternion";
            inst fn ReadQuaternion_Quaternion0(aDefault: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Quaternion = "ReadQuaternion";
            inst fn ReadRectOffset_1() -> __il::Gc<crate::UnityEngine::RectOffset> = "ReadRectOffset";
            inst fn ReadRectOffset_RectOffset0(aDefault: __il::Gc<crate::UnityEngine::RectOffset>) -> __il::Gc<crate::UnityEngine::RectOffset> = "ReadRectOffset";
            inst fn ReadRect_1() -> crate::UnityEngine::Rect = "ReadRect";
            inst fn ReadRect_Rect0(aDefault: crate::UnityEngine::Rect) -> crate::UnityEngine::Rect = "ReadRect";
            inst fn ReadVector2_2() -> crate::UnityEngine::Vector2 = "ReadVector2";
            inst fn ReadVector2_Il2CppString_Il2CppString1(aXName: __il::Gc<__il::Il2CppString>, aYName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Vector2 = "ReadVector2";
            inst fn ReadVector2_Vector2_0(aDefault: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2 = "ReadVector2";
            inst fn ReadVector3_2() -> crate::UnityEngine::Vector3 = "ReadVector3";
            inst fn ReadVector3_Il2CppString_Il2CppString_Il2CppString1(aXName: __il::Gc<__il::Il2CppString>, aYName: __il::Gc<__il::Il2CppString>, aZName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Vector3 = "ReadVector3";
            inst fn ReadVector3_Vector3_0(aDefault: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "ReadVector3";
            inst fn ReadVector4_1() -> crate::UnityEngine::Vector4 = "ReadVector4";
            inst fn ReadVector4_Vector4_0(aDefault: crate::UnityEngine::Vector4) -> crate::UnityEngine::Vector4 = "ReadVector4";
            virtual(22) fn Remove_Il2CppString0(aKey: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "Remove";
            virtual(24) fn Remove_JSONNode2(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "Remove";
            virtual(23) fn Remove_i32_1(aIndex: i32) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "Remove";
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(30) fn ToString_i32_1(aIndent: i32) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn WriteColor(aCol: crate::UnityEngine::Color) -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            inst fn WriteMatrix(aMatrix: crate::UnityEngine::Matrix4x4) -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            inst fn WriteQuaternion(aRot: crate::UnityEngine::Quaternion) -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            inst fn WriteRect(aRect: crate::UnityEngine::Rect) -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            inst fn WriteRectOffset(aRect: __il::Gc<crate::UnityEngine::RectOffset>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            abstract(31) fn WriteToStringBuilder(aSB: __il::Gc<crate::System::Text::StringBuilder>, aIndent: i32, aIndentInc: i32, aMode: crate::OVRSimpleJSON::JSONTextMode);
            inst fn WriteVector2(aVec: crate::UnityEngine::Vector2, aXName: __il::Gc<__il::Il2CppString>, aYName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            inst fn WriteVector3(aVec: crate::UnityEngine::Vector3, aXName: __il::Gc<__il::Il2CppString>, aYName: __il::Gc<__il::Il2CppString>, aZName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            inst fn WriteVector4(aVec: crate::UnityEngine::Vector4) -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            inst fn _ctor() = ".ctor";
            virtual(45) fn get_AsArray() -> __il::Gc<crate::OVRSimpleJSON::JSONArray>;
            virtual(39) fn get_AsBool() -> bool;
            virtual(33) fn get_AsDouble() -> f64;
            virtual(37) fn get_AsFloat() -> f32;
            virtual(35) fn get_AsInt() -> i32;
            virtual(41) fn get_AsLong() -> i64;
            virtual(46) fn get_AsObject() -> __il::Gc<crate::OVRSimpleJSON::JSONObject>;
            virtual(43) fn get_AsULong() -> u64;
            virtual(27) fn get_Children() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::OVRSimpleJSON::JSONNode>>>;
            virtual(11) fn get_Count() -> i32;
            inst fn get_DeepChildren() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::OVRSimpleJSON::JSONNode>>>;
            static fn get_EscapeBuilder() -> __il::Gc<crate::System::Text::StringBuilder>;
            virtual(18) fn get_Inline() -> bool;
            virtual(16) fn get_IsArray() -> bool;
            virtual(14) fn get_IsBoolean() -> bool;
            virtual(15) fn get_IsNull() -> bool;
            virtual(12) fn get_IsNumber() -> bool;
            virtual(17) fn get_IsObject() -> bool;
            virtual(13) fn get_IsString() -> bool;
            virtual(7) fn get_Item_Il2CppString1(aKey: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "get_Item";
            virtual(5) fn get_Item_i32_0(aIndex: i32) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "get_Item";
            inst fn get_Keys() -> crate::OVRSimpleJSON::JSONNode_KeyEnumerator;
            inst fn get_Linq() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OVRSimpleJSON::JSONNode>>>>;
            abstract(4) fn get_Tag() -> crate::OVRSimpleJSON::JSONNodeType;
            virtual(9) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Values() -> crate::OVRSimpleJSON::JSONNode_ValueEnumerator;
            static fn op_Equality(a: __il::Gc<crate::OVRSimpleJSON::JSONNode>, b: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn op_Implicit_Color18(aCol: crate::UnityEngine::Color) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Implicit_Il2CppString0(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Implicit_JSONNode1(d: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> __il::Gc<__il::Il2CppString> = "op_Implicit";
            static fn op_Implicit_JSONNode11(d: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> u64 = "op_Implicit";
            static fn op_Implicit_JSONNode13(d: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> bool = "op_Implicit";
            static fn op_Implicit_JSONNode22(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> crate::UnityEngine::Vector2 = "op_Implicit";
            static fn op_Implicit_JSONNode23(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> crate::UnityEngine::Vector3 = "op_Implicit";
            static fn op_Implicit_JSONNode24(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> crate::UnityEngine::Vector4 = "op_Implicit";
            static fn op_Implicit_JSONNode25(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> crate::UnityEngine::Color = "op_Implicit";
            static fn op_Implicit_JSONNode26(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> crate::UnityEngine::Quaternion = "op_Implicit";
            static fn op_Implicit_JSONNode27(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> crate::UnityEngine::Rect = "op_Implicit";
            static fn op_Implicit_JSONNode28(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> __il::Gc<crate::UnityEngine::RectOffset> = "op_Implicit";
            static fn op_Implicit_JSONNode3(d: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> f64 = "op_Implicit";
            static fn op_Implicit_JSONNode5(d: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> f32 = "op_Implicit";
            static fn op_Implicit_JSONNode7(d: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> i32 = "op_Implicit";
            static fn op_Implicit_JSONNode9(d: __il::Gc<crate::OVRSimpleJSON::JSONNode>) -> i64 = "op_Implicit";
            static fn op_Implicit_KeyValuePair_2_14(aKeyValue: crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OVRSimpleJSON::JSONNode>>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Implicit_Quaternion19(aRot: crate::UnityEngine::Quaternion) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Implicit_Rect20(aRect: crate::UnityEngine::Rect) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Implicit_RectOffset21(aRect: __il::Gc<crate::UnityEngine::RectOffset>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Implicit_Vector2_15(aVec: crate::UnityEngine::Vector2) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Implicit_Vector3_16(aVec: crate::UnityEngine::Vector3) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Implicit_Vector4_17(aVec: crate::UnityEngine::Vector4) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Implicit__cordl_bool12(b: bool) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Implicit_f32_4(n: f32) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Implicit_f64_2(n: f64) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Implicit_i32_6(n: i32) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Implicit_i64_8(n: i64) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Implicit_u64_10(n: u64) -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "op_Implicit";
            static fn op_Inequality(a: __il::Gc<crate::OVRSimpleJSON::JSONNode>, b: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(40) fn set_AsBool(value: bool);
            virtual(34) fn set_AsDouble(value: f64);
            virtual(38) fn set_AsFloat(value: f32);
            virtual(36) fn set_AsInt(value: i32);
            virtual(42) fn set_AsLong(value: i64);
            virtual(44) fn set_AsULong(value: u64);
            virtual(19) fn set_Inline(value: bool);
            virtual(8) fn set_Item_Il2CppString1(aKey: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::OVRSimpleJSON::JSONNode>) = "set_Item";
            virtual(6) fn set_Item_i32_0(aIndex: i32, value: __il::Gc<crate::OVRSimpleJSON::JSONNode>) = "set_Item";
            virtual(10) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONNode+Enumerator")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONNode/Enumerator", feature = "OVRSimpleJSON+JSONNode+Enumerator")]
    struct JSONNode_Enumerator {
        fields {
            pub _cordl_type: crate::OVRSimpleJSON::JSONNode_Enumerator_Type,
            pub m_Object: crate::System::Collections::Generic::Dictionary_2_Enumerator<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OVRSimpleJSON::JSONNode>>,
            pub m_Array: crate::System::Collections::Generic::List_1_Enumerator<__il::Gc<crate::OVRSimpleJSON::JSONNode>>,
        }
        types {
            #[cfg(feature = "OVRSimpleJSON+JSONNode+Enumerator+Type")]
            pub Type = crate::OVRSimpleJSON::JSONNode_Enumerator_Type;
        }
        methods {
            inst fn MoveNext() -> bool;
            inst fn _ctor_Dictionary_2_Enumerator1(aDictEnum: crate::System::Collections::Generic::Dictionary_2_Enumerator<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OVRSimpleJSON::JSONNode>>) = ".ctor";
            inst fn _ctor_List_1_Enumerator0(aArrayEnum: crate::System::Collections::Generic::List_1_Enumerator<__il::Gc<crate::OVRSimpleJSON::JSONNode>>) = ".ctor";
            inst fn get_Current() -> crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OVRSimpleJSON::JSONNode>>;
            inst fn get_IsValid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONNode+Enumerator+Type")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONNode/Enumerator/Type")]
    enum JSONNode_Enumerator_Type: i32 {
        Array = 1i32,
        None = 0i32,
        Object = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONNode+KeyEnumerator")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONNode/KeyEnumerator", feature = "OVRSimpleJSON+JSONNode+KeyEnumerator")]
    struct JSONNode_KeyEnumerator {
        fields {
            pub m_Enumerator: crate::OVRSimpleJSON::JSONNode_Enumerator,
        }
        methods {
            inst fn GetEnumerator() -> crate::OVRSimpleJSON::JSONNode_KeyEnumerator;
            inst fn MoveNext() -> bool;
            inst fn _ctor_Dictionary_2_Enumerator1(aDictEnum: crate::System::Collections::Generic::Dictionary_2_Enumerator<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OVRSimpleJSON::JSONNode>>) = ".ctor";
            inst fn _ctor_JSONNode_Enumerator2(aEnumerator: crate::OVRSimpleJSON::JSONNode_Enumerator) = ".ctor";
            inst fn _ctor_List_1_Enumerator0(aArrayEnum: crate::System::Collections::Generic::List_1_Enumerator<__il::Gc<crate::OVRSimpleJSON::JSONNode>>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONNode+LinqEnumerator")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONNode/LinqEnumerator", feature = "OVRSimpleJSON+JSONNode+LinqEnumerator")]
    class JSONNode_LinqEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OVRSimpleJSON::JSONNode>>>,
            crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OVRSimpleJSON::JSONNode>>>,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Node: __il::Gc<crate::OVRSimpleJSON::JSONNode>,
            pub m_Enumerator: crate::OVRSimpleJSON::JSONNode_Enumerator,
        }
        methods {
            inst fn Dispose();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OVRSimpleJSON::JSONNode>>>>;
            inst fn MoveNext() -> bool;
            ctor fn New(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>);
            inst fn Reset();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(aNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>) = ".ctor";
            inst fn get_Current() -> crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OVRSimpleJSON::JSONNode>>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONNode+ValueEnumerator")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONNode/ValueEnumerator", feature = "OVRSimpleJSON+JSONNode+ValueEnumerator")]
    struct JSONNode_ValueEnumerator {
        fields {
            pub m_Enumerator: crate::OVRSimpleJSON::JSONNode_Enumerator,
        }
        methods {
            inst fn GetEnumerator() -> crate::OVRSimpleJSON::JSONNode_ValueEnumerator;
            inst fn MoveNext() -> bool;
            inst fn _ctor_Dictionary_2_Enumerator1(aDictEnum: crate::System::Collections::Generic::Dictionary_2_Enumerator<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OVRSimpleJSON::JSONNode>>) = ".ctor";
            inst fn _ctor_JSONNode_Enumerator2(aEnumerator: crate::OVRSimpleJSON::JSONNode_Enumerator) = ".ctor";
            inst fn _ctor_List_1_Enumerator0(aArrayEnum: crate::System::Collections::Generic::List_1_Enumerator<__il::Gc<crate::OVRSimpleJSON::JSONNode>>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
        }
    }
}
