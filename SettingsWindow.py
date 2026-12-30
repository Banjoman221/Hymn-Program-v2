from PyQt6.QtCore import *
from PyQt6.QtGui import *
from PyQt6.QtWidgets import *
import os
import settingsModal as SettingsModal


def nonPrimaryMonitors():
    current = SettingsModal.gettingMonitor()
    return [m for m in SettingsModal.get_available_monitors() if m != current]


def get_CSV_File(parent):
    filename, _ = QFileDialog.getOpenFileName(
        parent, "Select CSV File", "", "CSV Files (*.csv)"
    )
    if not filename:
        return
    if not os.path.isfile(filename):
        QMessageBox.warning(parent, "Invalid File", "The selected CSV file could not be found.")
        return

    settings = SettingsModal.read_json_file()
    settings["csvFile"] = filename
    try:
        SettingsModal.write_json_file(settings)
    except OSError as exc:
        QMessageBox.warning(parent, "Save Failed", f"Could not save settings: {exc}")
        return

    if hasattr(parent, "reload_hymns"):
        parent.reload_hymns()


def get_Powerpoint(parent):
    filename, _ = QFileDialog.getOpenFileName(
        parent, "Select Powerpoint", "", "Powerpoint Files (*.pptx)"
    )
    if not filename:
        return
    if not os.path.isfile(filename):
        QMessageBox.warning(
            parent, "Invalid File", "The selected PowerPoint file could not be found."
        )
        return

    settings = SettingsModal.read_json_file()
    settings["powerpoint"] = filename
    try:
        SettingsModal.write_json_file(settings)
    except OSError as exc:
        QMessageBox.warning(parent, "Save Failed", f"Could not save settings: {exc}")


class Settings(QWidget):
    def __init__(self, hymnPic):
        super().__init__()
        self.setWindowTitle("Settings")
        self.setGeometry(200, 100, 500, 400)
        self.setFixedSize(500, 400)

        self.pendingSettings = SettingsModal.read_json_file()
        self.layout = QGridLayout()

        self.backGroundPreview = QLabel()
        self.backGroundPreview.setTextFormat(Qt.TextFormat.PlainText)
        self.backGroundPreview.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.backGroundPreview.setFixedHeight(180)
        self.backGroundPreview.setFixedWidth(300)
        self._set_preview_image(hymnPic)
        self.layout.addWidget(
            self.backGroundPreview, 0, 0, Qt.AlignmentFlag.AlignCenter
        )

        self.backGroundSetting = QLabel()
        self.backGroundSetting.setTextFormat(Qt.TextFormat.PlainText)
        self.backGroundSetting.setText(hymnPic)
        self.layout.addWidget(
            self.backGroundSetting, 1, 0, Qt.AlignmentFlag.AlignCenter
        )

        self.changeBackgroundButton = QPushButton("Upload New BackGround")
        self.changeBackgroundButton.clicked.connect(
            SettingsModal.safe(lambda: self.uploadingNewBackground())
        )
        self.layout.addWidget(
            self.changeBackgroundButton, 2, 0, Qt.AlignmentFlag.AlignRight
        )

        self.settingsRow = QHBoxLayout()
        self.settingsRow.setSpacing(10)
        self.settingsRow.addWidget(QLabel("Monitors:"))
        self.monitorSelect = QComboBox()
        current_monitor = self.pendingSettings["monitor"]
        if current_monitor:
            self.monitorSelect.addItem(current_monitor)
        self.monitorSelect.addItems(nonPrimaryMonitors())
        self.monitorSelect.setFixedWidth(180)
        self.monitorSelect.activated.connect(
            SettingsModal.safe(self.setMonitorSettings)
        )
        self.settingsRow.addWidget(self.monitorSelect)
        self.settingsRow.addStretch()
        self.settingsRow.addWidget(QLabel("   Dark Mode:"))
        self.darkModeCheckbox = QCheckBox()
        self.darkModeCheckbox.setChecked(bool(self.pendingSettings["darkmode"]))
        self.darkModeCheckbox.toggled.connect(
            SettingsModal.safe(self.setDarkModeSetting)
        )
        self.settingsRow.addWidget(self.darkModeCheckbox)

        self.darkLayoutWidget = QWidget()
        self.darkLayoutWidget.setLayout(self.settingsRow)
        self.layout.addWidget(
            self.darkLayoutWidget, 3, 0, Qt.AlignmentFlag.AlignLeft
        )

        self.saveButton = QPushButton("Save")
        self.saveButton.clicked.connect(
            SettingsModal.safe(lambda: self.savingSetting())
        )
        self.layout.addWidget(self.saveButton, 4, 0, Qt.AlignmentFlag.AlignLeft)

        self.saveAndExitButton = QPushButton("Save and Exit")
        self.saveAndExitButton.clicked.connect(
            SettingsModal.safe(lambda: self.savingSettingAndExit())
        )
        self.layout.addWidget(
            self.saveAndExitButton, 4, 0, Qt.AlignmentFlag.AlignRight
        )

        self.setLayout(self.layout)

    def _set_preview_image(self, path):
        pixmap = SettingsModal.load_pixmap(path)
        if not pixmap.isNull():
            self.backGroundPreview.setPixmap(pixmap)
            self.backGroundPreview.setScaledContents(True)
            self.backGroundPreview.setText("")
        else:
            self.backGroundPreview.setPixmap(QPixmap())
            self.backGroundPreview.setText("No Preview")

    def uploadingNewBackground(self):
        filename, _ = QFileDialog.getOpenFileName(
            self,
            "Select Image",
            "",
            "Image Files (*.png *.jpg *.jpeg *.bmp)",
        )
        if not filename:
            return
        newFileName = filename.replace("\\", "/")
        pixmap = SettingsModal.load_pixmap(newFileName)
        if pixmap.isNull():
            QMessageBox.warning(
                self, "Invalid Image", "The selected file is not a valid image."
            )
            return

        self._set_preview_image(newFileName)
        self.backGroundSetting.setText(newFileName)
        self.pendingSettings["background"] = newFileName

    def savingSetting(self):
        try:
            current = SettingsModal.read_json_file()
            current.update(self.pendingSettings)
            SettingsModal.write_json_file(current)
            return True
        except OSError as exc:
            QMessageBox.warning(
                self, "Save Failed", f"Could not save settings: {exc}"
            )
            return False

    def savingSettingAndExit(self):
        if self.savingSetting():
            self.close()

    def setMonitorSettings(self, index):
        ctext = self.monitorSelect.itemText(index)
        self.pendingSettings["monitor"] = ctext

    def setDarkModeSetting(self, checked):
        self.pendingSettings["darkmode"] = bool(checked)
        SettingsModal.apply_dark_mode(bool(checked))
