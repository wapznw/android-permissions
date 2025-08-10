use crate::Permission;

pub const CAMERA: Permission = Permission::from_static("android.permission.CAMERA");
pub const READ_EXTERNAL_STORAGE: Permission =
    Permission::from_static("android.permission.READ_EXTERNAL_STORAGE");
pub const WRITE_EXTERNAL_STORAGE: Permission =
    Permission::from_static("android.permission.WRITE_EXTERNAL_STORAGE");
pub const ACCESS_FINE_LOCATION: Permission =
    Permission::from_static("android.permission.ACCESS_FINE_LOCATION");
pub const ACCESS_COARSE_LOCATION: Permission =
    Permission::from_static("android.permission.ACCESS_COARSE_LOCATION");
pub const RECORD_AUDIO: Permission = Permission::from_static("android.permission.RECORD_AUDIO");

pub const POST_NOTIFICATIONS: Permission =
    Permission::from_static("android.permission.POST_NOTIFICATIONS");
pub const READ_MEDIA_IMAGES: Permission =
    Permission::from_static("android.permission.READ_MEDIA_IMAGES");
pub const READ_MEDIA_VIDEO: Permission =
    Permission::from_static("android.permission.READ_MEDIA_VIDEO");
pub const READ_MEDIA_AUDIO: Permission =
    Permission::from_static("android.permission.READ_MEDIA_AUDIO");

pub const READ_CONTACTS: Permission = Permission::from_static("android.permission.READ_CONTACTS");
pub const WRITE_CONTACTS: Permission = Permission::from_static("android.permission.WRITE_CONTACTS");
pub const GET_ACCOUNTS: Permission = Permission::from_static("android.permission.GET_ACCOUNTS");
pub const READ_CALENDAR: Permission = Permission::from_static("android.permission.READ_CALENDAR");
pub const WRITE_CALENDAR: Permission = Permission::from_static("android.permission.WRITE_CALENDAR");
pub const SEND_SMS: Permission = Permission::from_static("android.permission.SEND_SMS");
pub const RECEIVE_SMS: Permission = Permission::from_static("android.permission.RECEIVE_SMS");
pub const READ_SMS: Permission = Permission::from_static("android.permission.READ_SMS");
pub const CALL_PHONE: Permission = Permission::from_static("android.permission.CALL_PHONE");
pub const READ_PHONE_STATE: Permission =
    Permission::from_static("android.permission.READ_PHONE_STATE");
