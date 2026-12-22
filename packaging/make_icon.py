import os, sys
from PyQt5.QtCore import Qt, QRectF
from PyQt5.QtGui import QImage, QPainter, QColor, QFont, QFontDatabase, QPainterPath, QLinearGradient, QPen
from PyQt5.QtWidgets import QApplication

app = QApplication(sys.argv)
pkg_dir = r'E:\argos-translate-master\env\Lib\site-packages\argostranslategui'
img_dir = os.path.join(pkg_dir, 'img')
os.makedirs(img_dir, exist_ok=True)
font_file = r'C:\Windows\Fonts\msyhbd.ttc'
fid = QFontDatabase.addApplicationFont(font_file)
families = QFontDatabase.applicationFontFamilies(fid)
print('font families', families)
family = families[0] if families else 'Microsoft YaHei'

def render(size):
    img = QImage(size, size, QImage.Format_ARGB32)
    img.fill(Qt.transparent)
    p = QPainter(img)
    p.setRenderHint(QPainter.Antialiasing, True)
    p.setRenderHint(QPainter.TextAntialiasing, True)
    r = QRectF(2, 2, size - 4, size - 4)
    radius = size * 0.27
    grad = QLinearGradient(0, 0, 0, size)
    grad.setColorAt(0.0, QColor('#E07A52'))
    grad.setColorAt(1.0, QColor('#C8562E'))
    path = QPainterPath()
    path.addRoundedRect(r, radius, radius)
    p.fillPath(path, grad)
    pen = QPen(QColor(255, 255, 255, 42))
    pen.setWidthF(max(1.0, size * 0.012))
    p.setPen(pen)
    p.setBrush(Qt.NoBrush)
    p.drawRoundedRect(r.adjusted(1, 1, -1, -1), radius, radius)
    font = QFont(family)
    font.setBold(True)
    font.setPixelSize(int(size * 0.56))
    p.setFont(font)
    p.setPen(QColor('#FFFFFF'))
    p.drawText(QRectF(0, 0, size, size), Qt.AlignCenter, '译')
    p.end()
    return img

img = render(256)
png_path = os.path.join(img_dir, 'icon.png')
img.save(png_path, 'PNG')
print('saved', png_path, os.path.getsize(png_path))
