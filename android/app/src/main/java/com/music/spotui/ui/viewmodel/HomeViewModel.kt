package com.music.spotui.ui.viewmodel

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.music.spotui.data.api.Response
import com.music.spotui.data.entity.HomeFeedModel
import com.music.spotui.ui.repository.AppRepository
import dagger.hilt.android.lifecycle.HiltViewModel
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import javax.inject.Inject

/** Inicio only needs the home feed: one request instead of seven, so it opens fast. */
@HiltViewModel
class HomeViewModel @Inject constructor(private val repository: AppRepository) : ViewModel() {

    private val _home = MutableStateFlow<Response<HomeFeedModel>>(Response.Loading())
    val home: StateFlow<Response<HomeFeedModel>> = _home

    init {
        viewModelScope.launch(Dispatchers.IO) {
            repository.provideHomeFeed().collect { _home.value = it }
        }
    }
}
