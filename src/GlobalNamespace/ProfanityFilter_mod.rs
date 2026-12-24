use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ProfanityFilter")]
cordl_type! {
    #[il2cpp("", "ProfanityFilter", feature = "ProfanityFilter")]
    class ProfanityFilter: __il::Il2CppObject {
        fields {
            pub _trie: __il::Gc<crate::GlobalNamespace::ProfanityFilter_TrieNode>,
        }
        types {
            #[cfg(feature = "ProfanityFilter+TrieNode")]
            pub TrieNode = crate::GlobalNamespace::ProfanityFilter_TrieNode;
        }
        methods {
            static fn GetLeetEquivalent(c: __il::Il2CppChar) -> __il::Il2CppChar;
            static fn GetLookalikeLetters(c: __il::Il2CppChar) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Il2CppChar>>;
            inst fn IsProfane(word: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(wordList: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(wordList: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ProfanityFilter+TrieNode")]
cordl_type! {
    #[il2cpp("", "ProfanityFilter/TrieNode", feature = "ProfanityFilter+TrieNode")]
    class ProfanityFilter_TrieNode: __il::Il2CppObject {
        fields {
            pub _children: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Il2CppChar, __il::Gc<crate::GlobalNamespace::ProfanityFilter_TrieNode>>>,
            pub _shortestWord: i32,
        }
        methods {
            inst fn AddWord(word: __il::Gc<__il::Il2CppString>, index: i32);
            inst fn IsMatch(word: __il::Gc<__il::Il2CppString>, index: i32) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
