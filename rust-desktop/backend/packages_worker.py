import json
import os
import sys


def emit(obj):
    sys.stdout.write(json.dumps(obj, ensure_ascii=False) + "\n")
    sys.stdout.flush()


def main():
    if len(sys.argv) < 3:
        emit({"ok": False, "error": "bad arguments"})
        return 2
    mode = sys.argv[1]
    target = sys.argv[2]
    tmp_path = None
    try:
        from argostranslate import package
    except Exception as exc:
        emit({"ok": False, "error": "argostranslate 导入失败: %s" % exc})
        return 1
    try:
        if mode == "install-file":
            package.install_from_path(type(package.settings.package_data_dir)(target))
        elif mode == "install-json":
            tmp_path = target
            with open(target, "r", encoding="utf-8") as f:
                meta = json.load(f)
            pkg = package.AvailablePackage(meta)
            download_path = pkg.download()
            try:
                package.install_from_path(download_path)
            finally:
                try:
                    os.remove(download_path)
                except OSError:
                    pass
        else:
            emit({"ok": False, "error": "unknown mode"})
            return 2
        emit({"ok": True})
        return 0
    except Exception as exc:
        emit({"ok": False, "error": str(exc)})
        return 1
    finally:
        if tmp_path:
            try:
                os.remove(tmp_path)
            except OSError:
                pass


if __name__ == "__main__":
    sys.exit(main())