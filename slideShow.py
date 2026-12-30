from PyQt6.QtCore import *
from PyQt6.QtGui import *
from PyQt6.QtWidgets import *
import logging
import settingsModal as SettingsModal
from screeninfo import get_monitors

logger = logging.getLogger("HymnOS")


class Slide(QMainWindow):
    closed = pyqtSignal()

    BASE_WIDTH = 1920.0

    @staticmethod
    def font_sizes(theHymn, scale):
        nameSize = int(230 * scale)
        if len(theHymn) >= 25:
            nameSize = int(200 * scale)
        numSize = int(275 * scale)
        topMargin = int(40 * scale)
        return nameSize, numSize, topMargin

    def __init__(self, theHymn, num, hymnPic):
        super().__init__()
        self.setWindowTitle("Hymn Slide V2")

        monWidth = 1920
        selected_monitor = SettingsModal.gettingMonitor()
        try:
            for m in get_monitors():
                if m.name == selected_monitor:
                    monWidth = m.width
                    self.move(int(m.x), int(m.y))
        except Exception as exc:
            logger.warning("Could not enumerate monitors: %s", exc)

        scale = monWidth / Slide.BASE_WIDTH

        self.layout = QGridLayout()
        self.layout.setContentsMargins(0, 0, 0, 0)
        self.layout.setSpacing(0)
        self.layoutVertical = QVBoxLayout()
        self.layoutVertical.setContentsMargins(0, 0, 0, 0)
        self.layoutVertical.setSpacing(0)
        self.layoutVertical.setAlignment(
            Qt.AlignmentFlag.AlignVCenter | Qt.AlignmentFlag.AlignHCenter
        )

        backGround = QLabel(self)
        pixmap = SettingsModal.load_pixmap(hymnPic)
        if not pixmap.isNull():
            backGround.setPixmap(pixmap)
        backGround.setScaledContents(True)
        backGround.setSizePolicy(
            QSizePolicy.Policy.Ignored, QSizePolicy.Policy.Ignored
        )
        self.layout.addWidget(backGround, 0, 0)

        hymnName = QLabel()
        hymnName.setTextFormat(Qt.TextFormat.PlainText)
        hymnName.setText(str(theHymn))
        hymnName.setWordWrap(True)
        hymnName.setAlignment(
            Qt.AlignmentFlag.AlignVCenter | Qt.AlignmentFlag.AlignHCenter
        )
        hymnName.adjustSize()

        nameSize, numSize, topMargin = Slide.font_sizes(str(theHymn), scale)

        hymnName.setStyleSheet(
            f"color: black; font-family: ALGERIAN; font-size: {nameSize}px;margin-top: {topMargin}px;"
        )

        self.layoutVertical.addWidget(hymnName)

        hymnNum = QLabel()
        hymnNum.setTextFormat(Qt.TextFormat.PlainText)
        hymnNum.setText(str(num))
        hymnNum.setAlignment(
            Qt.AlignmentFlag.AlignVCenter | Qt.AlignmentFlag.AlignHCenter
        )
        hymnNum.adjustSize()
        hymnNum.setStyleSheet(
            f"color: black; font-family: ALGERIAN; font-size: {numSize}px"
        )
        self.layoutVertical.addWidget(hymnNum)

        self.layout.addLayout(self.layoutVertical, 0, 0)

        self.widget = QWidget()
        self.widget.setLayout(self.layout)
        self.setCentralWidget(self.widget)

        self.showMaximized()
        self.showFullScreen()

    def closeEvent(self, event):
        self.closed.emit()
        super().closeEvent(event)
