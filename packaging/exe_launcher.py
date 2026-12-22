"""Entry point used by PyInstaller to build the Argos Translate GUI exe."""

# NOTE: onnxruntime must be imported before PyQt5 on this machine; importing it
# after Qt has been loaded crashes with a native DLL initialization error.
import onnxruntime  # noqa: F401

from argostranslategui import gui

if __name__ == "__main__":
    gui.main()