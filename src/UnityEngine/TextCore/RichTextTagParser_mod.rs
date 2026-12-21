use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+RichTextTagParser")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "RichTextTagParser", feature = "UnityEngine+TextCore+RichTextTagParser")]
    class RichTextTagParser: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+TextCore+RichTextTagParser+ParseError")]
            pub ParseError = crate::UnityEngine::TextCore::RichTextTagParser_ParseError;
            #[cfg(feature = "UnityEngine+TextCore+RichTextTagParser+Segment")]
            pub Segment = crate::UnityEngine::TextCore::RichTextTagParser_Segment;
            #[cfg(feature = "UnityEngine+TextCore+RichTextTagParser+Tag")]
            pub Tag = crate::UnityEngine::TextCore::RichTextTagParser_Tag;
            #[cfg(feature = "UnityEngine+TextCore+RichTextTagParser+TagType")]
            pub TagType = crate::UnityEngine::TextCore::RichTextTagParser_TagType;
            #[cfg(feature = "UnityEngine+TextCore+RichTextTagParser+TagTypeInfo")]
            pub TagTypeInfo = crate::UnityEngine::TextCore::RichTextTagParser_TagTypeInfo;
            #[cfg(feature = "UnityEngine+TextCore+RichTextTagParser+TagUnitType")]
            pub TagUnitType = crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType;
            #[cfg(feature = "UnityEngine+TextCore+RichTextTagParser+TagValue")]
            pub TagValue = crate::UnityEngine::TextCore::RichTextTagParser_TagValue;
            #[cfg(feature = "UnityEngine+TextCore+RichTextTagParser+TagValueType")]
            pub TagValueType = crate::UnityEngine::TextCore::RichTextTagParser_TagValueType;
        }
        methods {
            static fn AddLink(_cordl_type: crate::UnityEngine::TextCore::RichTextTagParser_TagType, value: __il::Gc<__il::Il2CppString>, links: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<i32, crate::UnityEngine::TextCore::RichTextTagParser_TagType, __il::Gc<__il::Il2CppString>>>>) -> i32;
            static fn ApplyStateToSegment(input: __il::Gc<__il::Il2CppString>, tags: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::RichTextTagParser_Tag>>, segments: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::RichTextTagParser_Segment>>);
            static fn CreateTextGenerationSettingsArray(tgs: __il::ByRefMut<crate::UnityEngine::TextCore::NativeTextGenerationSettings>, links: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<i32, crate::UnityEngine::TextCore::RichTextTagParser_TagType, __il::Gc<__il::Il2CppString>>>>, hyperlinkColor: crate::UnityEngine::Color);
            static fn CreateTextSpan(segment: crate::UnityEngine::TextCore::RichTextTagParser_Segment, tgs: __il::ByRefMut<crate::UnityEngine::TextCore::NativeTextGenerationSettings>, links: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<i32, crate::UnityEngine::TextCore::RichTextTagParser_TagType, __il::Gc<__il::Il2CppString>>>>, hyperlinkColor: crate::UnityEngine::Color) -> crate::UnityEngine::TextCore::TextSpan;
            static fn FindTags(inputStr: __il::Gc<__il::Il2CppString>, errors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_ParseError>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::RichTextTagParser_Tag>>;
            static fn GenerateSegments(input: __il::Gc<__il::Il2CppString>, tags: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::RichTextTagParser_Tag>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::RichTextTagParser_Segment>>;
            static fn PickResultingTags(allTags: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::RichTextTagParser_Tag>>, input: __il::Gc<__il::Il2CppString>, atPosition: i32, applicableTags: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::RichTextTagParser_Tag>>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::RichTextTagParser_Tag>>;
            static fn SpanToEnum(tagCandidate: crate::System::ReadOnlySpan_1<char>, tagType: __il::ByRefMut<crate::UnityEngine::TextCore::RichTextTagParser_TagType>, error: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, attribute: __il::ByRefMut<crate::System::ReadOnlySpan_1<char>>) -> bool;
            static fn tagMatch(tagCandidate: crate::System::ReadOnlySpan_1<char>, tagName: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+RichTextTagParser+ParseError")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "RichTextTagParser/ParseError", feature = "UnityEngine+TextCore+RichTextTagParser+ParseError")]
    class RichTextTagParser_ParseError: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_ParseError>>,
        }
        fields {
            pub position: i32,
            pub message: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(7) fn Equals_RichTextTagParser_ParseError1(other: __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_ParseError>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(message: __il::Gc<__il::Il2CppString>, position: i32);
            virtual(6) fn PrintMembers(builder: __il::Gc<crate::System::Text::StringBuilder>) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>, position: i32) = ".ctor";
            virtual(5) fn get_EqualityContract() -> __il::Gc<crate::System::Type>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+RichTextTagParser+Segment")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "RichTextTagParser/Segment", feature = "UnityEngine+TextCore+RichTextTagParser+Segment")]
    struct RichTextTagParser_Segment {
        fields {
            pub tags: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::RichTextTagParser_Tag>>,
            pub start: i32,
            pub end: i32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+RichTextTagParser+Tag")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "RichTextTagParser/Tag", feature = "UnityEngine+TextCore+RichTextTagParser+Tag")]
    struct RichTextTagParser_Tag {
        fields {
            pub tagType: crate::UnityEngine::TextCore::RichTextTagParser_TagType,
            pub isClosing: bool,
            pub start: i32,
            pub end: i32,
            pub value: __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+RichTextTagParser+TagType")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "RichTextTagParser/TagType")]
    enum RichTextTagParser_TagType: i32 {
        Align = 1i32,
        AllCaps = 2i32,
        Alpha = 3i32,
        Bold = 4i32,
        Br = 5i32,
        CSpace = 7i32,
        Color = 6i32,
        Font = 8i32,
        FontWeight = 9i32,
        Hyperlink = 0i32,
        Indent = 11i32,
        Italic = 10i32,
        LineHeight = 12i32,
        LineIndent = 13i32,
        Link = 14i32,
        Lowercase = 15i32,
        Mark = 16i32,
        Mspace = 17i32,
        NoBr = 18i32,
        NoParse = 19i32,
        Size = 21i32,
        SmallCaps = 22i32,
        Space = 23i32,
        Sprite = 24i32,
        Strikethrough = 20i32,
        Style = 25i32,
        Subscript = 26i32,
        Superscript = 27i32,
        Underline = 28i32,
        Unknown = 30i32,
        Uppercase = 29i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+RichTextTagParser+TagTypeInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "RichTextTagParser/TagTypeInfo", feature = "UnityEngine+TextCore+RichTextTagParser+TagTypeInfo")]
    class RichTextTagParser_TagTypeInfo: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagTypeInfo>>,
        }
        fields {
            pub TagType: crate::UnityEngine::TextCore::RichTextTagParser_TagType,
            pub name: __il::Gc<__il::Il2CppString>,
            pub valueType: crate::UnityEngine::TextCore::RichTextTagParser_TagValueType,
            pub unitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(7) fn Equals_RichTextTagParser_TagTypeInfo1(other: __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagTypeInfo>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(tagType: crate::UnityEngine::TextCore::RichTextTagParser_TagType, name: __il::Gc<__il::Il2CppString>, valueType: crate::UnityEngine::TextCore::RichTextTagParser_TagValueType, unitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType);
            virtual(6) fn PrintMembers(builder: __il::Gc<crate::System::Text::StringBuilder>) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(tagType: crate::UnityEngine::TextCore::RichTextTagParser_TagType, name: __il::Gc<__il::Il2CppString>, valueType: crate::UnityEngine::TextCore::RichTextTagParser_TagValueType, unitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType) = ".ctor";
            virtual(5) fn get_EqualityContract() -> __il::Gc<crate::System::Type>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+RichTextTagParser+TagUnitType")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "RichTextTagParser/TagUnitType")]
    enum RichTextTagParser_TagUnitType: i32 {
        FontUnits = 1i32,
        Percentage = 2i32,
        Pixels = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+RichTextTagParser+TagValue")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "RichTextTagParser/TagValue", feature = "UnityEngine+TextCore+RichTextTagParser+TagValue")]
    class RichTextTagParser_TagValue: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>>,
        }
        fields {
            pub _cordl_type: crate::UnityEngine::TextCore::RichTextTagParser_TagValueType,
            pub m_stringValue: __il::Gc<__il::Il2CppString>,
            pub m_numericalValue: f32,
            pub m_colorValue: crate::UnityEngine::Color,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(7) fn Equals_RichTextTagParser_TagValue1(other: __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_Color0(value: crate::UnityEngine::Color);
            ctor fn New_Il2CppString1(value: __il::Gc<__il::Il2CppString>);
            virtual(6) fn PrintMembers(builder: __il::Gc<crate::System::Text::StringBuilder>) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Color0(value: crate::UnityEngine::Color) = ".ctor";
            inst fn _ctor_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_ColorValue() -> crate::UnityEngine::Color;
            virtual(5) fn get_EqualityContract() -> __il::Gc<crate::System::Type>;
            inst fn get_NumericalValue() -> f32;
            inst fn get_StringValue() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+RichTextTagParser+TagValueType")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "RichTextTagParser/TagValueType")]
    enum RichTextTagParser_TagValueType: i32 {
        ColorValue = 4i32,
        None = 0i32,
        NumericalValue = 1i32,
        StringValue = 2i32,
    }
}
