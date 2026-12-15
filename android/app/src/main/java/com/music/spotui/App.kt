package com.music.spotui

import android.annotation.SuppressLint
import android.os.Build
import androidx.annotation.RequiresApi
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Scaffold
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.hilt.navigation.compose.hiltViewModel
import androidx.navigation.NavHostController
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import com.music.spotui.ui.components.MiniPlayer
import com.music.spotui.ui.navigation.MainBottomNavigation
import com.music.spotui.ui.navigation.MainSideNavigation
import com.music.spotui.ui.navigation.MyNavHost
import com.music.spotui.ui.navigation.Routes


@RequiresApi(Build.VERSION_CODES.S)
@SuppressLint("UnusedMaterial3ScaffoldPaddingParameter")
@Composable
fun App() {
    val bottomBarState = rememberSaveable { (mutableStateOf(true)) }
    val bottomBarPlayerState = rememberSaveable { (mutableStateOf(true)) }
    val navController = rememberNavController()
    val navBackStackEntry by navController.currentBackStackEntryAsState()
    val currentRoute = navBackStackEntry?.destination?.route

    val playerViewModel: com.music.spotui.ui.viewmodel.PlayerViewModel = hiltViewModel()
    val playerState by playerViewModel.currentSongTitle
    var lastRoute by remember { mutableStateOf<String?>(null) }
    // Incremented each time the user re-taps the Search bottom-nav icon while
    // already on the search route, so SearchScreen can focus its text field.
    var searchFocusTrigger by remember { mutableStateOf(0) }

    LaunchedEffect(currentRoute, playerState) {
        if (currentRoute != Routes.Player.route) {
            bottomBarState.value = when (currentRoute) {
                Routes.Login.route, Routes.Queue.route -> false
                else -> true
            }
            bottomBarPlayerState.value = when (currentRoute) {
                Routes.Login.route, Routes.Queue.route -> false
                else -> playerState.isNotEmpty()
            }
        }
        lastRoute = currentRoute
    }

    val scope = androidx.compose.runtime.rememberCoroutineScope()
    val context = androidx.compose.ui.platform.LocalContext.current

    LaunchedEffect(navController) {
        // Process any cold-start deep link intent that launched the app
        com.music.spotui.util.DeepLinkHandler.consumePendingUri()?.let { uri ->
            com.music.spotui.util.DeepLinkHandler.processUri(
                uri,
                context,
                navController,
                playerViewModel,
                scope
            )
        }
        // Process any new deep link intent while the app is active
        com.music.spotui.util.DeepLinkHandler.deepLinkFlow.collect { uri ->
            com.music.spotui.util.DeepLinkHandler.processUri(
                uri,
                context,
                navController,
                playerViewModel,
                scope
            )
        }
    }

    BoxWithConstraints(modifier = Modifier.fillMaxSize()) {
        val wide = when (com.music.spotui.data.preferences.Appearance.navigationId) {
            "lateral" -> true
            "inferior" -> false
            else -> maxWidth > maxHeight
        }
        if (wide) {
            // Lying down (a TV, or a phone turned sideways), or chosen in Ajustes → Apariencia:
            // the tabs move to a rail on the left and the mini player sits under the content,
            // leaving the height to it.
            WideApp(
                navController = navController,
                bottomBarState = bottomBarState,
                bottomBarPlayerState = bottomBarPlayerState,
                searchFocusTrigger = searchFocusTrigger,
                onSearchReselected = { searchFocusTrigger++ },
            )
        } else {
            Scaffold(
                modifier = Modifier.fillMaxSize(),
                bottomBar = {
                    MainBottomNavigation(
                        navController = navController,
                        bottomBarState = bottomBarState,
                        bottomBarPlayerState,
                        onSearchReselected = { searchFocusTrigger++ }
                    )
                }
            ) { pad ->
                // Screens end above the tab bar and mini player, so nothing hides behind them.
                Box(Modifier.padding(bottom = pad.calculateBottomPadding())) {
                    MyNavHost(navHostController = navController, searchFocusTrigger = searchFocusTrigger)
                }
            }
        }
    }
}

@RequiresApi(Build.VERSION_CODES.S)
@Composable
private fun WideApp(
    navController: NavHostController,
    bottomBarState: MutableState<Boolean>,
    bottomBarPlayerState: MutableState<Boolean>,
    searchFocusTrigger: Int,
    onSearchReselected: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxSize()
            .background(Color.Black)
    ) {
        if (bottomBarState.value) {
            MainSideNavigation(navController, onSearchReselected)
        }
        Box(
            modifier = Modifier
                .weight(1f)
                .fillMaxHeight()
        ) {
            MyNavHost(navHostController = navController, searchFocusTrigger = searchFocusTrigger)
            WideMiniPlayer(
                visible = bottomBarState.value && bottomBarPlayerState.value,
                navController = navController,
                modifier = Modifier.align(Alignment.BottomCenter),
            )
        }
    }
}

/** The mini player along the bottom of the wide layout, over a fade to black. */
@Composable
private fun WideMiniPlayer(visible: Boolean, navController: NavHostController, modifier: Modifier) {
    AnimatedVisibility(
        visible = visible,
        modifier = modifier,
        enter = slideInVertically(initialOffsetY = { it }),
        exit = slideOutVertically(targetOffsetY = { it }),
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .background(Brush.verticalGradient(listOf(Color.Transparent, Color.Black)))
                .padding(top = 16.dp, bottom = 8.dp)
        ) {
            MiniPlayer(navController)
        }
    }
}
