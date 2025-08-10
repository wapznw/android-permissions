package com.mui.permission;
import android.app.Activity;
import android.app.Fragment;
import android.app.FragmentManager;
import android.content.Context;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.Bundle;
import java.util.HashMap;
import android.util.Log;
public class PermissionFragment extends Fragment {
    private static final String TAG = "PermissionFragment";

    private static final String ARG_PERMISSIONS = "PERMISSIONS";
    private static final String ARG_CALLBACK_PTR = "CALLBACK_PTR";
    private static final int REQUEST_CODE = 888;

    private static native void nativeOnRequestResult(long callbackPtr, String[] permissions, boolean[] granted);

    public static void requestPermissions(android.app.Activity activity, String[] permissions, long callbackPtr) {
        FragmentManager fm = activity.getFragmentManager();
        PermissionFragment existingFragment = (PermissionFragment) fm.findFragmentByTag("rust_permission_fragment");
        if (existingFragment != null) {
            return;
        }

        Bundle args = new Bundle();
        args.putStringArray(ARG_PERMISSIONS, permissions);
        args.putLong(ARG_CALLBACK_PTR, callbackPtr);

        PermissionFragment fragment = new PermissionFragment();
        fragment.setArguments(args);

        fm.beginTransaction()
        .add(fragment, "rust_permission_fragment")
        .commit();
    }

    public static boolean checkPermission(Activity activity, String permission) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.M) {
            return true;
        }
        // 直接使用 Activity.checkSelfPermission，这是 API 23+ 的标准方法
        return activity.checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED;
    }


    @Override
    public void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        if (getArguments() != null) {
            String[] permissions = getArguments().getStringArray(ARG_PERMISSIONS);
            if (permissions != null) {
                if (Build.VERSION.SDK_INT < Build.VERSION_CODES.M) {
                    finishRequest(true);
                } else {
                    requestPermissions(permissions, REQUEST_CODE);
                }
            }
        }
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] grantResults) {
        if (requestCode == REQUEST_CODE) {
            finishRequest(false);
        }
    }

    private void finishRequest(boolean preMarshmallowSuccess) {
        Bundle args = getArguments();
        if (args == null) {
            removeSelf();
            return;
        }
        
        long callbackPtr = args.getLong(ARG_CALLBACK_PTR, 0);
        String[] permissions = args.getStringArray(ARG_PERMISSIONS);

        if (callbackPtr != 0 && permissions != null) {
            boolean[] granted = new boolean[permissions.length];
            if (preMarshmallowSuccess) {
                for (int i = 0; i < granted.length; i++) {
                    granted[i] = true;
                }
            } else {
                Activity activity = getActivity();
                if (activity == null) {
                    removeSelf();
                    return;
                }
                for (int i = 0; i < granted.length; i++) {
                    granted[i] = activity.checkSelfPermission(permissions[i]) == PackageManager.PERMISSION_GRANTED;
                }
            }

            nativeOnRequestResult(callbackPtr, permissions, granted);
        }
        removeSelf();
    }

    private void removeSelf() {
        if (isAdded() && getActivity() != null) {
            getActivity().getFragmentManager().beginTransaction().remove(this).commit();
        }
    }
}