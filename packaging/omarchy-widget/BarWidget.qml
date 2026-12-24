import QtQuick
import Quickshell
import Quickshell.Io
import qs.Commons
import qs.Commons as Commons
import qs.Ui

// Appel Discord en cours, lu en direct sur la prise de Dionysos Glass (src-tauri/src/remote.rs).
// Clic : la carte de l'appel. Clic droit : couper ou rouvrir le micro. Clic du milieu : couper le son.
BarWidget {
  id: root
  moduleName: "piwi.dionysos-glass"
  implicitWidth: button.implicitWidth
  implicitHeight: button.implicitHeight
  // Appli fermée : rien dans la barre.
  visible: running

  property bool running: false
  property string channel: ""
  property string server: ""
  property int people: 0
  property bool mute: false
  property bool deaf: false
  property bool camera: false
  property bool popupOpen: false
  readonly property bool inCall: channel !== ""

  function close() { popupOpen = false }

  // Les noms de salon viennent de Discord : jamais de balises, et une longueur bornée.
  function plain(value, max) {
    const text = String(value ?? "").replace(/[<>&\u0000-\u001f]/g, " ").trim()
    return text.length > max ? text.slice(0, max - 1) + "…" : text
  }

  function read(line) {
    if (line.length > 4096) return
    try {
      const call = JSON.parse(line)
      channel = plain(call.channel, 60)
      server = plain(call.server, 60)
      people = Math.max(0, Math.min(999, Number(call.people) || 0))
      mute = call.mute === true
      deaf = call.deaf === true
      camera = call.camera === true
    } catch (e) {
      console.warn("dionysos-glass:", e)
    }
  }

  function act(action) { Quickshell.execDetached(["dionysos-glass", "--call", action]) }

  Translations { id: strings; directory: Qt.resolvedUrl("i18n") }

  Socket {
    id: link
    path: Quickshell.env("XDG_RUNTIME_DIR") + "/dionysos-glass.sock"
    connected: true
    onConnectedChanged: {
      root.running = connected
      if (connected) {
        write("follow\n")
        flush()
      } else {
        root.channel = ""
        root.close()
      }
    }
    parser: SplitParser { onRead: line => root.read(line) }
  }

  // Attend l'ouverture de l'appli ; s'arrête dès qu'elle répond.
  Timer {
    interval: 5000
    repeat: true
    running: !root.running
    onTriggered: link.connected = true
  }

  WidgetButton {
    id: button
    anchors.fill: parent
    bar: root.bar
    text: {
      const icon = root.deaf ? "󰟎" : root.mute ? "󰍭" : root.inCall ? "󰍬" : "󰋋"
      return root.inCall && !root.bar?.vertical ? icon + " " + root.plain(root.channel, 18) : icon
    }
    dimmed: !root.inCall
    tooltipText: root.inCall ? strings.t("tooltip.call").arg(root.channel) : strings.t("tooltip.idle")
    onPressed: function(mouseButton) {
      if (mouseButton === Qt.RightButton) root.act("toggle-mute")
      else if (mouseButton === Qt.MiddleButton) root.act("toggle-deafen")
      else root.popupOpen = !root.popupOpen
    }
  }

  component Label: Text {
    textFormat: Text.PlainText
    width: parent.width
    elide: Text.ElideRight
    color: Commons.Color.popups.text
    font.family: Style.font.family
    font.pixelSize: Style.font.body
  }

  component Action: Button {
    width: parent.width
    leftAlign: true
    foreground: Commons.Color.popups.text
  }

  PopupCard {
    id: popup
    anchorItem: root
    bar: root.bar
    owner: root
    open: root.popupOpen
    contentWidth: popup.fittedContentWidth(Style.space(260))
    contentHeight: popup.fittedContentHeight(column.implicitHeight)

    Column {
      id: column
      width: parent.width
      spacing: Style.space(6)

      Label {
        text: root.inCall ? root.channel : strings.t("idle")
        font.pixelSize: Style.font.subtitle
        font.bold: true
      }
      Label {
        visible: root.inCall
        opacity: 0.7
        text: [root.server, strings.tn("people", root.people).arg(Commons.I18n.formatNumber(root.people))].filter(s => s).join(" · ")
      }
      Action {
        iconText: root.mute ? "󰍭" : "󰍬"
        text: strings.t(root.mute ? "unmute" : "mute")
        selected: root.mute
        onClicked: root.act("toggle-mute")
      }
      Action {
        iconText: root.deaf ? "󰟎" : "󰋋"
        text: strings.t(root.deaf ? "undeafen" : "deafen")
        selected: root.deaf
        onClicked: root.act("toggle-deafen")
      }
      Action {
        visible: root.inCall
        iconText: root.camera ? "󰕧" : "󰕨"
        text: strings.t(root.camera ? "camera.off" : "camera.on")
        selected: root.camera
        onClicked: root.act("toggle-camera")
      }
      Action {
        visible: root.inCall
        iconText: "󰏵"
        text: strings.t("leave")
        onClicked: { root.act("leave"); root.close() }
      }
    }
  }
}
