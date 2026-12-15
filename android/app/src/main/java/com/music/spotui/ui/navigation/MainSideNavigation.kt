package com.music.spotui.ui.navigation

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.NavigationRailItemDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.navigation.NavHostController
import androidx.navigation.compose.currentBackStackEntryAsState
import com.music.spotui.ui.components.SpotinVinyl
import com.music.spotui.ui.tv.tvFocusRing

/**
 * The landscape stand-in for the bottom bar: Home, Search and Library down the left edge, where
 * they don't eat into a wide screen's little height and the remote reaches them with Left.
 */
@Composable
fun MainSideNavigation(navController: NavHostController, onSearchReselected: () -> Unit = {}) {
    val navItems = TABS
    val navStack by navController.currentBackStackEntryAsState()
    val currentRoute = navStack?.destination?.route
    val rootRoutes = navItems.map { it.route }
    var currentTab by rememberSaveable { mutableStateOf(Routes.Home.route) }
    if (currentRoute in rootRoutes) {
        currentTab = currentRoute!!
    }

    NavigationRail(
        modifier = Modifier.fillMaxHeight(),
        containerColor = Color.Black,
        windowInsets = androidx.compose.foundation.layout.WindowInsets(0, 0, 0, 0),
        header = {
            Spacer(Modifier.height(20.dp))
            SpotinVinyl(Modifier.size(40.dp))
            Spacer(Modifier.height(28.dp))
        },
    ) {
        navItems.forEach { item ->
            val selected = currentTab == item.route
            NavigationRailItem(
                selected = selected,
                onClick = { navigateToTab(navController, item.route, currentTab, currentRoute, onSearchReselected) },
                icon = { Icon(painter = painterResource(id = item.icon), contentDescription = item.label) },
                label = { Text(text = item.label, fontSize = 12.sp) },
                modifier = Modifier
                    .padding(vertical = 6.dp)
                    .tvFocusRing(androidx.compose.foundation.shape.RoundedCornerShape(16.dp)),
                colors = NavigationRailItemDefaults.colors(
                    selectedIconColor = Color.White,
                    selectedTextColor = Color.White,
                    unselectedIconColor = Color.Gray,
                    unselectedTextColor = Color.Gray,
                    indicatorColor = Color.White.copy(alpha = 0.12f),
                ),
            )
        }
    }
}
