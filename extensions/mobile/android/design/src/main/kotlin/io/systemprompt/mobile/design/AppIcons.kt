package io.systemprompt.mobile.design

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.unit.dp

/**
 * The icons the components draw: line icons on a 24 unit grid at a 2 unit stroke, as SVG path data, tinted
 * by whoever draws them. Drawn here so the app carries no icon library.
 */
object AppIcons {
    val ChevronRight: ImageVector by lazy { lineIcon("ChevronRight", "M9 6 L15 12 L9 18") }

    val Close: ImageVector by lazy { lineIcon("Close", "M6 6 L18 18 M18 6 L6 18") }

    val Back: ImageVector by lazy { lineIcon("Back", "M19 12 L5 12 M11 6 L5 12 L11 18") }

    val SignOut: ImageVector by lazy {
        lineIcon("SignOut", "M10 4 L5 4 L5 20 L10 20 M15 8 L19 12 L15 16 M19 12 L9 12")
    }

    val Key: ImageVector by lazy {
        lineIcon(
            "Key",
            "M8 15.5 C5.8 15.5 4 13.7 4 11.5 C4 9.3 5.8 7.5 8 7.5 C10.2 7.5 12 9.3 12 11.5 C12 13.7 10.2 15.5",
            "8 15.5 M12 11.5 L20 11.5 L20 14.5 M17 11.5 L17 14"
        )
    }

    val Lock: ImageVector by lazy {
        lineIcon("Lock", "M6 11 L18 11 L18 21 L6 21 Z M8.5 11 L8.5 7.5 C8.5 3.5 15.5 3.5 15.5 7.5 L15.5 11")
    }

    val Browser: ImageVector by lazy {
        lineIcon(
            "Browser",
            "M12 3 C17 3 21 7 21 12 C21 17 17 21 12 21 C7 21 3 17 3 12 C3 7 7 3 12 3 Z M3 12 L21 12 M12 3 C9.5",
            "6 9.5 18 12 21 C14.5 18 14.5 6 12 3"
        )
    }

    val Code: ImageVector by lazy {
        lineIcon("Code", "M4 7 L20 7 L20 17 L4 17 Z M7.5 12 L7.51 12 M12 12 L12.01 12 M16.5 12 L16.51 12")
    }

    val Info: ImageVector by lazy {
        lineIcon(
            "Info",
            "M12 3 C17 3 21 7 21 12 C21 17 17 21 12 21 C7 21 3 17 3 12 C3 7 7 3 12 3 Z M12 11 L12 16.5 M12 7.5",
            "L12 7.51"
        )
    }

    val Check: ImageVector by lazy { lineIcon("Check", "M5 12.5 L10 17.5 L19 7") }

    val Alert: ImageVector by lazy { lineIcon("Alert", "M12 3.5 L21.5 20 L2.5 20 Z M12 10 L12 14 M12 17 L12 17.01") }

    val Offline: ImageVector by lazy {
        lineIcon(
            "Offline",
            "M2 9 C7.5 4 16.5 4 22 9 M5.5 12.5 C9.2 9.3 14.8 9.3 18.5 12.5 M9 16 C10.8 14.7 13.2 14.7",
            "15 16 M12 19.5 L12 19.51 M3 3 L21 21"
        )
    }

    val Refresh: ImageVector by lazy {
        lineIcon(
            "Refresh",
            "M20 12 C20 16.4 16.4 20 12 20 C7.6 20 4 16.4 4 12 C4 7.6 7.6 4 12 4 C14.8 4 17.2 5.4 18.6",
            "7.6 M19 3 L19 8 L14 8"
        )
    }

    val Phone: ImageVector by lazy {
        lineIcon(
            "Phone",
            "M8 2.5 L16 2.5 C17.1 2.5 18 3.4 18 4.5 L18 19.5 C18 20.6 17.1 21.5 16 21.5 L8 21.5 C6.9",
            "21.5 6 20.6 6 19.5 L6 4.5 C6 3.4 6.9 2.5 8 2.5 Z M11 18.5 L13 18.5"
        )
    }

    val Inbox: ImageVector by lazy {
        lineIcon(
            "Inbox",
            "M3 13 L6 4 L18 4 L21 13 L21 20 L3 20 Z M3 13 L8 13 L9.5 16 L14.5 16 L16 13 L21 13"
        )
    }

    val Home: ImageVector by lazy {
        lineIcon(
            "Home",
            "M3.5 10.5 L12 3.5 L20.5 10.5 M5.5 9 L5.5 20 L18.5 20 L18.5 9 M10 20 L10 14 L14 14 L14 20"
        )
    }

    val Chat: ImageVector by lazy { lineIcon("Chat", "M4 5 L20 5 L20 16 L10 16 L5 20 L5 16 L4 16 Z") }

    val Runs: ImageVector by lazy { lineIcon("Runs", "M7 4.5 L19 12 L7 19.5 Z") }

    val Approval: ImageVector by lazy {
        lineIcon(
            "Approval",
            "M12 2.5 L20 5.5 L20 11 C20 16 16.5 19.8 12 21.5 C7.5 19.8 4 16 4 11 L4 5.5 Z M8.5 12 L11",
            "14.5 L15.5 9.5"
        )
    }

    val Document: ImageVector by lazy {
        lineIcon(
            "Document",
            "M6 2.5 L14 2.5 L19 7.5 L19 21.5 L6 21.5 Z M14 2.5 L14 7.5 L19 7.5 M9 12.5 L16 12.5 M9 16.5",
            "L16 16.5"
        )
    }

    val Preferences: ImageVector by lazy {
        lineIcon(
            "Preferences",
            "M4 7 L20 7 M4 17 L20 17 M9 4.5 L9 9.5 M15 14.5 L15 19.5"
        )
    }

    val Add: ImageVector by lazy { lineIcon("Add", "M12 5 L12 19 M5 12 L19 12") }

    val Schedule: ImageVector by lazy {
        lineIcon(
            "Schedule",
            "M12 4 C16.4 4 20 7.6 20 12 C20 16.4 16.4 20 12 20 C7.6 20 4 16.4 4 12 C4 7.6 7.6 4 12 4 Z",
            "M12 8 L12 12 L15 14"
        )
    }

    val Send: ImageVector by lazy { lineIcon("Send", "M4 12 L20 4 L14 20 L11 13 Z M11 13 L20 4") }

    val Stop: ImageVector by lazy { lineIcon("Stop", "M7 7 L17 7 L17 17 L7 17 Z") }

    val Microphone: ImageVector by lazy {
        lineIcon(
            "Microphone",
            "M12 3 C10.3 3 9 4.3 9 6 L9 11 C9 12.7 10.3 14 12 14 C13.7 14 15 12.7 15 11 L15 6 C15 4.3 13.7 3 12 3 Z",
            "M5.5 11 C5.5 14.6 8.4 17.5 12 17.5 C15.6 17.5 18.5 14.6 18.5 11 M12 17.5 L12 21 M9 21 L15 21"
        )
    }

    val Camera: ImageVector by lazy {
        lineIcon(
            "Camera",
            "M4 8 L8 8 L9.5 5.5 L14.5 5.5 L16 8 L20 8 L20 19 L4 19 Z M12 10 C13.9 10 15.5 11.6 15.5 13.5 C15.5",
            "15.4 13.9 17 12 17 C10.1 17 8.5 15.4 8.5 13.5 C8.5 11.6 10.1 10 12 10 Z"
        )
    }

    val Photo: ImageVector by lazy {
        lineIcon("Photo", "M4 5 L20 5 L20 19 L4 19 Z M4 16 L9 11 L13 15 L15.5 12.5 L20 17 M15.5 8.5 L15.51 8.5")
    }

    val Attach: ImageVector by lazy {
        lineIcon(
            "Attach",
            "M16.5 7 L9 14.5 C8.2 15.3 8.2 16.6 9 17.4 C9.8 18.2 11.1 18.2 11.9 17.4 L19 10.3 C20.6 8.7 20.6 6.1",
            "19 4.5 C17.4 2.9 14.8 2.9 13.2 4.5 L6 11.7 C3.6 14.1 3.6 17.9 6 20.3 C8.4 22.7 12.2 22.7 14.6 20.3 L20 15"
        )
    }

    val Tool: ImageVector by lazy {
        lineIcon(
            "Tool",
            "M14.5 3.5 C12.3 3.5 10.5 5.3 10.5 7.5 C10.5 8.1 10.6 8.6 10.8 9.1 L3.5 16.4 L3.5 20.5 L7.6 20.5 L14.9",
            "13.2 C15.4 13.4 15.9 13.5 16.5 13.5 C18.7 13.5 20.5 11.7 20.5 9.5 L17.5 11 L15 9 L15 6.5 Z"
        )
    }

    /** The brand mark: the chevron and slash of the product's icon (storage/files/images/icon.svg). */
    val Mark: ImageVector by lazy {
        lineIcon("Mark", "M14 10 L8 16 L14 22 M24 10 L18 22", grid = MARK_GRID, stroke = MARK_STROKE)
    }
}

private const val ICON_GRID = 24f
private const val ICON_STROKE = 2f
private const val MARK_GRID = 32f
private const val MARK_STROKE = 2.75f

private fun lineIcon(
    name: String,
    vararg path: String,
    grid: Float = ICON_GRID,
    stroke: Float = ICON_STROKE
): ImageVector = ImageVector.Builder(
    name = name,
    defaultWidth = grid.dp,
    defaultHeight = grid.dp,
    viewportWidth = grid,
    viewportHeight = grid
).addPath(
    pathData = addPathNodes(path.joinToString(" ")),
    stroke = SolidColor(Color.Black),
    strokeLineWidth = stroke,
    strokeLineCap = StrokeCap.Round,
    strokeLineJoin = StrokeJoin.Round
).build()
