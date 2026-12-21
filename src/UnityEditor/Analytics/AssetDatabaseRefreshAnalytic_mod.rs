use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+AssetDatabaseRefreshAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "AssetDatabaseRefreshAnalytic", feature = "UnityEditor+Analytics+AssetDatabaseRefreshAnalytic")]
    class AssetDatabaseRefreshAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase, fields_at = 0x2c {
        fields {
            pub isV2: bool,
            pub Imports_Imported: i64,
            pub Imports_ImportedInProcess: i64,
            pub Imports_ImportedOutOfProcess: i64,
            pub Imports_Refresh: i64,
            pub Imports_DomainReload: i64,
            pub CacheServer_MetadataRequested: i64,
            pub CacheServer_MetadataDownloaded: i64,
            pub CacheServer_MetadataFailedToDownload: i64,
            pub CacheServer_MetadataUploaded: i64,
            pub CacheServer_ArtifactsFailedToUpload: i64,
            pub CacheServer_MetadataVersionsDownloaded: i64,
            pub CacheServer_MetadataMatched: i64,
            pub CacheServer_ArtifactsDownloaded: i64,
            pub CacheServer_ArtifactFilesDownloaded: i64,
            pub CacheServer_ArtifactFilesFailedToDownload: i64,
            pub CacheServer_ArtifactsUploaded: i64,
            pub CacheServer_ArtifactFilesUploaded: i64,
            pub CacheServer_ArtifactFilesFailedToUpload: i64,
            pub CacheServer_Connects: i64,
            pub CacheServer_Disconnects: i64,
        }
        methods {
            static fn CreateAssetDatabaseRefreshAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::AssetDatabaseRefreshAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
