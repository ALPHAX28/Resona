package com.resona.music.ui.components

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import coil3.compose.SubcomposeAsyncImage
import coil3.request.CachePolicy
import coil3.request.ImageRequest
import coil3.request.crossfade
import com.resona.music.data.InnerTubeClient
import com.resona.music.data.NetworkMonitor
import com.resona.music.ui.theme.currentGlassPalette
import kotlinx.coroutines.delay

@Composable
fun ShimmerBox(
    modifier: Modifier = Modifier,
    shape: Shape = RoundedCornerShape(14.dp),
    showSpinner: Boolean = false,
) {
    val palette = currentGlassPalette()
    val transition = rememberInfiniteTransition(label = "shimmer")
    val shift by transition.animateFloat(
        initialValue = -300f,
        targetValue = 700f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 1250, easing = LinearEasing),
            repeatMode = RepeatMode.Restart,
        ),
        label = "shimmerShift",
    )

    val base = if (palette.isDark) palette.cardBg.copy(alpha = 0.85f) else palette.pillBg
    val highlight = if (palette.isDark) palette.pillActiveBg.copy(alpha = 0.55f) else palette.pillActiveBg

    Box(
        modifier = modifier
            .clip(shape)
            .background(
                Brush.linearGradient(
                    colors = listOf(base, highlight, base),
                    start = Offset(shift, shift * 0.4f),
                    end = Offset(shift + 280f, shift * 0.4f + 280f),
                ),
            )
            .border(1.dp, palette.subtleBorder, shape),
        contentAlignment = Alignment.Center,
    ) {
        if (showSpinner) {
            CircularProgressIndicator(
                modifier = Modifier.size(18.dp),
                strokeWidth = 2.dp,
                color = palette.textMuted.copy(alpha = 0.7f),
            )
        }
    }
}

/**
 * Persistent self-healing artwork view matching Resona Desktop:
 * shows frosted shimmer while loading/retrying and never gets stuck in a failed state on slow networks.
 */
@Composable
fun ResonaArtwork(
    url: String?,
    contentDescription: String?,
    modifier: Modifier = Modifier,
    cornerRadius: Dp = 14.dp,
    circle: Boolean = false,
    networkMonitor: NetworkMonitor? = null,
    targetSizePx: Int = 480,
) {
    val palette = currentGlassPalette()
    val context = LocalContext.current
    val shape: Shape = if (circle) CircleShape else RoundedCornerShape(cornerRadius)
    val normalizedUrl = remember(url, targetSizePx) {
        InnerTubeClient.upgradeThumbUrl(url, size = targetSizePx)
    }

    var retryGeneration by remember(normalizedUrl) { mutableIntStateOf(0) }
    var retryingError by remember(normalizedUrl) { mutableStateOf(false) }

    // Continuous exponential backoff retry when slow network fails thumbnail fetch
    LaunchedEffect(normalizedUrl, retryingError, retryGeneration) {
        if (retryingError && !normalizedUrl.isNullOrBlank()) {
            val waitMs = (1500L * (1 shl retryGeneration.coerceAtMost(3))).coerceAtMost(10_000L)
            delay(waitMs)
            retryingError = false
            retryGeneration += 1
        }
    }

    // Immediate retry trigger whenever device connectivity restores
    LaunchedEffect(networkMonitor, normalizedUrl) {
        networkMonitor?.reconnectEvents?.collect {
            if (!normalizedUrl.isNullOrBlank()) {
                retryingError = false
                retryGeneration += 1
            }
        }
    }

    Box(
        modifier = modifier
            .clip(shape)
            .background(palette.cardBg)
            .border(0.8.dp, palette.subtleBorder, shape),
        contentAlignment = Alignment.Center,
    ) {
        if (normalizedUrl.isNullOrBlank()) {
            Icon(
                imageVector = Icons.Rounded.MusicNote,
                contentDescription = contentDescription,
                tint = palette.textMuted.copy(alpha = 0.65f),
                modifier = Modifier.size(22.dp),
            )
        } else {
            val request = remember(normalizedUrl, retryGeneration) {
                ImageRequest.Builder(context)
                    .data(normalizedUrl)
                    .memoryCacheKey("${normalizedUrl}_v$retryGeneration")
                    .diskCachePolicy(CachePolicy.ENABLED)
                    .memoryCachePolicy(CachePolicy.ENABLED)
                    .crossfade(220)
                    .build()
            }

            SubcomposeAsyncImage(
                model = request,
                contentDescription = contentDescription,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
                loading = {
                    ShimmerBox(modifier = Modifier.fillMaxSize(), shape = shape, showSpinner = true)
                },
                error = {
                    LaunchedEffect(retryGeneration) { retryingError = true }
                    ShimmerBox(modifier = Modifier.fillMaxSize(), shape = shape, showSpinner = true)
                },
            )
        }
    }
}
