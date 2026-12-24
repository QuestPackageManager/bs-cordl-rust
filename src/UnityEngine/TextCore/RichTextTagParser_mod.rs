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
            #[cfg(feature = "UnityEngine+TextCore+RichTextTagParser+ValueID")]
            pub ValueID = crate::UnityEngine::TextCore::RichTextTagParser_ValueID;
        }
        methods {
            static fn AddLink(_cordl_type: crate::UnityEngine::TextCore::RichTextTagParser_TagType, value: __il::Gc<__il::Il2CppString>, links: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<i32, crate::UnityEngine::TextCore::RichTextTagParser_TagType, __il::Gc<__il::Il2CppString>>>>) -> i32;
            static fn ApplyStateToSegment(input: __il::Gc<__il::Il2CppString>, tags: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::RichTextTagParser_Tag>>, segments: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::RichTextTagParser_Segment>>);
            static fn ContainsFontTag(text: __il::Gc<__il::Il2CppString>) -> bool;
            static fn ContainsGradientTag(text: __il::Gc<__il::Il2CppString>) -> bool;
            static fn ContainsNobrTags(text: __il::Gc<__il::Il2CppString>) -> bool;
            static fn ContainsSpriteTag(text: __il::Gc<__il::Il2CppString>) -> bool;
            static fn ContainsStyleTags(text: __il::Gc<__il::Il2CppString>) -> bool;
            static fn CreateTextGenerationSettingsArray(tgs: __il::ByRefMut<crate::UnityEngine::TextCore::NativeTextGenerationSettings>, links: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<i32, crate::UnityEngine::TextCore::RichTextTagParser_TagType, __il::Gc<__il::Il2CppString>>>>, hyperlinkColor: crate::UnityEngine::Color, pixelsPerPoint: f32, textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>);
            static fn CreateTextSpan(segment: crate::UnityEngine::TextCore::RichTextTagParser_Segment, tgs: __il::ByRefMut<crate::UnityEngine::TextCore::NativeTextGenerationSettings>, links: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<i32, crate::UnityEngine::TextCore::RichTextTagParser_TagType, __il::Gc<__il::Il2CppString>>>>, hyperlinkColor: crate::UnityEngine::Color, pixelsPerPoint: f32) -> crate::UnityEngine::TextCore::TextSpan;
            static fn FindTags(inputStr: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>, preprocessingOnly: bool, errors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_ParseError>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::RichTextTagParser_Tag>>;
            static fn GenerateSegments(input: __il::Gc<__il::Il2CppString>, tags: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::RichTextTagParser_Tag>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::RichTextTagParser_Segment>>;
            static fn GetAttributeSpan(attributeSection: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            static fn HasFontTags(text: __il::Gc<__il::Il2CppString>, textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>, fontAssetNames: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>) -> bool;
            static fn HasGradientTags(text: __il::Gc<__il::Il2CppString>, textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>, gradientAssetNames: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>) -> bool;
            static fn HasSpriteTags(text: __il::Gc<__il::Il2CppString>, textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>, spriteAssetNames: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>) -> bool;
            static fn HexCharToInt(hex: __il::Il2CppChar) -> i32;
            static fn MayNeedParsing(text: __il::Gc<__il::Il2CppString>) -> bool;
            static fn ParseAlphaAttribute(attributeSection: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>;
            static fn ParseColorAttribute(attributeSection: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>;
            static fn ParseHref(attributeSection: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>;
            static fn ParsePaddingAttribute(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>;
            static fn ParseSpriteAttributes(attributeSection: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>, unicode: __il::ByRefMut<__il::Il2CppChar>, spriteAssetValue: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>>, glyphMetricsValue: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>>, tintValue: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>>, scaleValue: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>>, colorValue: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>>, spriteAssetNameOut: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn ParseTagUnitType(attributeSection: __il::ByRefMut<crate::System::ReadOnlySpan_1<__il::Il2CppChar>>) -> crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType;
            static fn PickResultingTags(allTags: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::RichTextTagParser_Tag>>, input: __il::Gc<__il::Il2CppString>, atPosition: i32, applicableTags: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::RichTextTagParser_Tag>>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::RichTextTagParser_Tag>>;
            static fn PreloadFontAssetsFromTags(text: __il::Gc<__il::Il2CppString>, textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>);
            static fn PreloadGradientAssetsFromTags(text: __il::Gc<__il::Il2CppString>, textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>);
            static fn PreloadSpriteAssetsFromTags(text: __il::Gc<__il::Il2CppString>, textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>);
            static fn SpanToEnum(tagCandidate: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, tagType: __il::ByRefMut<crate::UnityEngine::TextCore::RichTextTagParser_TagType>, error: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, attribute: __il::ByRefMut<crate::System::ReadOnlySpan_1<__il::Il2CppChar>>) -> bool;
            static fn TryGetSimpleHref(attributeSection: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, hrefValue: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn tagMatch(tagCandidate: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, tagName: __il::Gc<__il::Il2CppString>) -> bool;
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
            pub value2: __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>,
            pub value3: __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>,
            pub value4: __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>,
            pub value5: __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>,
            pub nestingLevel: i8,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+RichTextTagParser+TagType")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "RichTextTagParser/TagType")]
    enum RichTextTagParser_TagType: i32 {
        Action = 40i32,
        Align = 1i32,
        AllCaps = 2i32,
        Alpha = 3i32,
        Bold = 4i32,
        Br = 5i32,
        CSpace = 7i32,
        Color = 6i32,
        Cr = 41i32,
        Font = 8i32,
        FontWeight = 9i32,
        Gradient = 10i32,
        Hyperlink = 0i32,
        Indent = 12i32,
        Italic = 11i32,
        LineHeight = 13i32,
        LineIndent = 14i32,
        Link = 15i32,
        Lowercase = 16i32,
        Margin = 17i32,
        MarginLeft = 18i32,
        MarginRight = 19i32,
        Mark = 20i32,
        Material = 38i32,
        Mspace = 21i32,
        Nbsp = 44i32,
        NoBr = 22i32,
        NoParse = 23i32,
        Page = 39i32,
        Pos = 37i32,
        Rotate = 36i32,
        Shy = 45i32,
        Size = 25i32,
        SmallCaps = 26i32,
        Space = 27i32,
        Sprite = 28i32,
        Strikethrough = 24i32,
        Style = 29i32,
        Subscript = 30i32,
        Superscript = 31i32,
        Underline = 32i32,
        Unknown = 46i32,
        Uppercase = 33i32,
        VOffset = 34i32,
        Width = 35i32,
        Zwj = 43i32,
        Zwsp = 42i32,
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
        FontUnits = 2i32,
        Percentage = 3i32,
        Pixels = 1i32,
        Unknown = 0i32,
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
            pub unit: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType,
            pub m_stringValue: __il::Gc<__il::Il2CppString>,
            pub m_numericalValue: f32,
            pub m_colorValue: crate::UnityEngine::Color,
            pub m_vector4Value: crate::UnityEngine::Vector4,
            pub m_glyphMetricsValue: crate::UnityEngine::TextCore::GlyphMetrics,
            pub m_boolValue: bool,
            pub m_ID: crate::System::Nullable_1<crate::UnityEngine::TextCore::RichTextTagParser_ValueID>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(7) fn Equals_RichTextTagParser_TagValue1(other: __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_Color_Nullable_1_1(value: crate::UnityEngine::Color, id: crate::System::Nullable_1<crate::UnityEngine::TextCore::RichTextTagParser_ValueID>);
            ctor fn New_GlyphMetrics_Nullable_1_4(value: crate::UnityEngine::TextCore::GlyphMetrics, id: crate::System::Nullable_1<crate::UnityEngine::TextCore::RichTextTagParser_ValueID>);
            ctor fn New_Il2CppString_Nullable_1_2(value: __il::Gc<__il::Il2CppString>, id: crate::System::Nullable_1<crate::UnityEngine::TextCore::RichTextTagParser_ValueID>);
            ctor fn New_Vector4_Nullable_1_3(value: crate::UnityEngine::Vector4, id: crate::System::Nullable_1<crate::UnityEngine::TextCore::RichTextTagParser_ValueID>);
            ctor fn New__cordl_bool_Nullable_1_5(value: bool, id: crate::System::Nullable_1<crate::UnityEngine::TextCore::RichTextTagParser_ValueID>);
            ctor fn New_f32_RichTextTagParser_TagUnitType_Nullable_1_0(value: f32, tagUnitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType, id: crate::System::Nullable_1<crate::UnityEngine::TextCore::RichTextTagParser_ValueID>);
            virtual(6) fn PrintMembers(builder: __il::Gc<crate::System::Text::StringBuilder>) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Color_Nullable_1_1(value: crate::UnityEngine::Color, id: crate::System::Nullable_1<crate::UnityEngine::TextCore::RichTextTagParser_ValueID>) = ".ctor";
            inst fn _ctor_GlyphMetrics_Nullable_1_4(value: crate::UnityEngine::TextCore::GlyphMetrics, id: crate::System::Nullable_1<crate::UnityEngine::TextCore::RichTextTagParser_ValueID>) = ".ctor";
            inst fn _ctor_Il2CppString_Nullable_1_2(value: __il::Gc<__il::Il2CppString>, id: crate::System::Nullable_1<crate::UnityEngine::TextCore::RichTextTagParser_ValueID>) = ".ctor";
            inst fn _ctor_Vector4_Nullable_1_3(value: crate::UnityEngine::Vector4, id: crate::System::Nullable_1<crate::UnityEngine::TextCore::RichTextTagParser_ValueID>) = ".ctor";
            inst fn _ctor__cordl_bool_Nullable_1_5(value: bool, id: crate::System::Nullable_1<crate::UnityEngine::TextCore::RichTextTagParser_ValueID>) = ".ctor";
            inst fn _ctor_f32_RichTextTagParser_TagUnitType_Nullable_1_0(value: f32, tagUnitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType, id: crate::System::Nullable_1<crate::UnityEngine::TextCore::RichTextTagParser_ValueID>) = ".ctor";
            inst fn get_BoolValue() -> bool;
            inst fn get_ColorValue() -> crate::UnityEngine::Color;
            virtual(5) fn get_EqualityContract() -> __il::Gc<crate::System::Type>;
            inst fn get_GlyphMetricsValue() -> crate::UnityEngine::TextCore::GlyphMetrics;
            inst fn get_ID() -> crate::System::Nullable_1<crate::UnityEngine::TextCore::RichTextTagParser_ValueID>;
            inst fn get_NumericalValue() -> f32;
            inst fn get_StringValue() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Vector4Value() -> crate::UnityEngine::Vector4;
            static fn op_Equality(left: __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>, right: __il::Gc<crate::UnityEngine::TextCore::RichTextTagParser_TagValue>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+RichTextTagParser+TagValueType")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "RichTextTagParser/TagValueType")]
    enum RichTextTagParser_TagValueType: i32 {
        BoolValue = 6i32,
        ColorValue = 3i32,
        GlyphMetricsValue = 5i32,
        None = 0i32,
        NumericalValue = 1i32,
        StringValue = 2i32,
        Vector4Value = 4i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+RichTextTagParser+ValueID")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "RichTextTagParser/ValueID")]
    enum RichTextTagParser_ValueID: i32 {
        AssetID = 2i32,
        Color = 0i32,
        GlyphMetrics = 3i32,
        Gradient = 7i32,
        Padding = 1i32,
        Scale = 4i32,
        SpriteColor = 6i32,
        Tint = 5i32,
    }
}
