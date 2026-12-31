package com.resona.music.ui.components

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Image
import androidx.compose.foundation.MarqueeSpacing
import androidx.compose.foundation.background
import androidx.compose.foundation.basicMarquee
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.LightMode
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.Person
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.PlaylistAddCheck
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import kotlinx.coroutines.delay
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.draw.scale
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInParent
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.PlatformTextStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.resona.music.R
import com.resona.music.data.NetworkMonitor
import com.resona.music.model.MediaCardItem
import com.resona.music.model.TrackItem
import com.resona.music.ui.theme.ResonaWaveMint
import com.resona.music.ui.theme.currentGlassPalette

val LocalQueuedTrackIds = staticCompositionLocalOf<Set<String>> { emptySet() }

@Composable
fun AnimatedLikeHeartButton(
    isLiked: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    buttonSize: Dp = 36.dp,
    iconSize: Dp = 20.dp,
    inactiveTint: Color? = null,
) {
    val palette = currentGlassPalette()
    var prevLiked by remember { mutableStateOf(isLiked) }
    var popping by remember { mutableStateOf(false) }

    LaunchedEffect(isLiked) {
        if (isLiked && !prevLiked) {
            popping = true
            delay(150L)
            popping = false
        }
        prevLiked = isLiked
    }

    val popScale by animateFloatAsState(
        targetValue = if (popping) 1.34f else 1f,
        animationSpec = spring(dampingRatio = 0.44f, stiffness = Spring.StiffnessMedium),
        label = "heartPopScale",
    )
    val tint by animateColorAsState(
        targetValue = if (isLiked) ResonaWaveMint else (inactiveTint ?: palette.textMuted),
        animationSpec = tween(220),
        label = "heartTint",
    )

    IconButton(onClick = onClick, modifier = modifier.size(buttonSize)) {
        Box(contentAlignment = Alignment.Center) {
            AnimatedVisibility(
                visible = popping,
                enter = fadeIn(tween(110)) + scaleIn(initialScale = 0.45f, animationSpec = tween(150)),
                exit = fadeOut(tween(220)) + scaleOut(targetScale = 1.65f, animationSpec = tween(220)),
            ) {
                Box(
                    modifier = Modifier
                        .size(iconSize * 1.45f)
                        .clip(CircleShape)
                        .background(ResonaWaveMint.copy(alpha = 0.28f)),
                )
            }
            Icon(
                imageVector = if (isLiked) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                contentDescription = if (isLiked) "Liked track" else "Like track",
                tint = tint,
                modifier = Modifier
                    .size(iconSize)
                    .scale(popScale),
            )
        }
    }
}

@Composable
fun GlassCard(
    modifier: Modifier = Modifier,
    shape: Shape = RoundedCornerShape(18.dp),
    backgroundColor: Color? = null,
    borderColor: Color? = null,
    onClick: (() -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    val palette = currentGlassPalette()
    val interaction = remember { MutableInteractionSource() }
    val pressed by interaction.collectIsPressedAsState()
    val scale by animateFloatAsState(
        targetValue = if (pressed && onClick != null) 0.975f else 1f,
        animationSpec = spring(dampingRatio = 0.72f, stiffness = Spring.StiffnessMedium),
        label = "cardScale",
    )

    Column(
        modifier = modifier
            .scale(scale)
            .clip(shape)
            .background(backgroundColor ?: palette.cardBg)
            .border(0.8.dp, borderColor ?: palette.subtleBorder, shape)
            .then(
                if (onClick != null) {
                    Modifier.clickable(interactionSource = interaction, indication = null, onClick = onClick)
                } else Modifier,
            ),
        content = content,
    )
}

@Composable
fun FrostedPillButton(
    text: String,
    modifier: Modifier = Modifier,
    leadingIcon: ImageVector? = null,
    primary: Boolean = false,
    accentTone: Color? = null,
    compact: Boolean = false,
    onClick: () -> Unit,
) {
    val palette = currentGlassPalette()
    val bg = when {
        primary -> accentTone ?: palette.ctaBg
        else -> palette.pillBg
    }
    val fg = when {
        primary -> palette.ctaFg
        else -> palette.textPrimary
    }
    val interaction = remember { MutableInteractionSource() }
    val pressed by interaction.collectIsPressedAsState()
    val scale by animateFloatAsState(
        targetValue = if (pressed) 0.95f else 1f,
        animationSpec = spring(dampingRatio = 0.75f, stiffness = Spring.StiffnessMediumLow),
        label = "pillScale",
    )

    Row(
        modifier = modifier
            .scale(scale)
            .height(if (compact) 34.dp else 40.dp)
            .clip(CircleShape)
            .background(bg)
            .border(0.8.dp, if (primary) Color.Transparent else palette.specularBorder, CircleShape)
            .clickable(interactionSource = interaction, indication = null, onClick = onClick)
            .padding(horizontal = if (compact) 12.dp else 16.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally),
    ) {
        if (leadingIcon != null) {
            Icon(
                imageVector = leadingIcon,
                contentDescription = null,
                tint = fg,
                modifier = Modifier.size(if (compact) 15.dp else 17.dp),
            )
        }
        Text(
            text = text,
            color = fg,
            fontSize = if (compact) 12.sp else 13.5.sp,
            fontWeight = if (primary) FontWeight.Bold else FontWeight.SemiBold,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
fun PageBackPill(onBack: () -> Unit, modifier: Modifier = Modifier) {
    FrostedPillButton(
        text = "Back",
        leadingIcon = Icons.AutoMirrored.Rounded.ArrowBack,
        primary = false,
        compact = true,
        onClick = onBack,
        modifier = modifier,
    )
}

/**
 * Minimal, spacious Top Floating Header:
 * Shows ONLY the clean Resona emblem orb, a wide animated Search capsule, theme toggle, and profile avatar.
 * Smoothly morphs with a spring transition into an expanded top search bar when active.
 */
@Composable
fun ResonaMobileTopBar(
    sectionTitle: String,
    isDark: Boolean,
    isOnline: Boolean,
    profileInitials: String,
    searchExpanded: Boolean,
    searchQuery: String,
    onOpenSearch: () -> Unit,
    onCloseSearch: () -> Unit,
    onSearchQueryChange: (String) -> Unit,
    onSearchSubmit: () -> Unit,
    onToggleTheme: () -> Unit,
    onOpenAccount: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = currentGlassPalette()
    val prompts = remember {
        listOf(
            "Search songs, artists...",
            "Search albums & playlists...",
            "Find moods or podcasts...",
        )
    }
    var promptIdx by remember { mutableIntStateOf(0) }
    LaunchedEffect(searchExpanded) {
        if (!searchExpanded) {
            while (true) {
                delay(3800L)
                promptIdx = (promptIdx + 1) % prompts.size
            }
        }
    }

    AnimatedContent(
        targetState = searchExpanded,
        transitionSpec = {
            (fadeIn(tween(220)) + scaleIn(
                initialScale = 0.94f,
                animationSpec = spring(dampingRatio = 0.80f, stiffness = Spring.StiffnessMediumLow),
            )).togetherWith(fadeOut(tween(150)) + scaleOut(targetScale = 0.95f))
        },
        label = "topSearchMorph",
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp, vertical = 8.dp),
    ) { expanded ->
        if (!expanded) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(50.dp)
                    .clip(CircleShape)
                    .background(palette.dockBg)
                    .border(0.8.dp, palette.specularBorder, CircleShape)
                    .padding(horizontal = 7.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                // Clean Icon-only Resona Emblem Orb (no redundant title text clutter)
                Box(modifier = Modifier.size(36.dp)) {
                    Box(
                        modifier = Modifier
                            .fillMaxSize()
                            .clip(CircleShape)
                            .background(Color(0xFF0A101E))
                            .border(
                                1.dp,
                                if (isOnline) ResonaWaveMint.copy(alpha = 0.38f) else palette.warning.copy(alpha = 0.65f),
                                CircleShape,
                            ),
                        contentAlignment = Alignment.Center,
                    ) {
                        Image(
                            painter = painterResource(id = R.drawable.ic_resona_wave),
                            contentDescription = "Resona",
                            modifier = Modifier.size(22.dp),
                        )
                    }
                    if (!isOnline) {
                        Box(
                            modifier = Modifier
                                .align(Alignment.BottomEnd)
                                .size(10.dp)
                                .clip(CircleShape)
                                .background(palette.warning)
                                .border(1.5.dp, palette.dockBg, CircleShape),
                        )
                    }
                }

                // Spacious, Animated Top Search Capsule
                val searchInteraction = remember { MutableInteractionSource() }
                val searchPressed by searchInteraction.collectIsPressedAsState()
                val searchScale by animateFloatAsState(
                    targetValue = if (searchPressed) 0.97f else 1f,
                    animationSpec = spring(dampingRatio = 0.72f, stiffness = Spring.StiffnessMedium),
                    label = "topSearchPress",
                )
                Row(
                    modifier = Modifier
                        .weight(1f)
                        .scale(searchScale)
                        .height(36.dp)
                        .clip(CircleShape)
                        .background(palette.pillBg)
                        .border(0.8.dp, palette.subtleBorder, CircleShape)
                        .clickable(interactionSource = searchInteraction, indication = null, onClick = onOpenSearch)
                        .padding(horizontal = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Search,
                        contentDescription = "Search",
                        tint = ResonaWaveMint.copy(alpha = 0.9f),
                        modifier = Modifier.size(17.dp),
                    )
                    AnimatedContent(
                        targetState = prompts[promptIdx],
                        transitionSpec = {
                            (fadeIn(tween(300)) + slideInVertically { it / 2 })
                                .togetherWith(fadeOut(tween(200)) + slideOutVertically { -it / 2 })
                        },
                        label = "searchHintCycle",
                        modifier = Modifier.weight(1f),
                    ) { hint ->
                        Text(
                            text = hint,
                            color = palette.textMuted,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Medium,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }

                // Profile Avatar Orb (Theme control lives inside Account & Settings)
                Box(
                    modifier = Modifier
                        .size(36.dp)
                        .clip(CircleShape)
                        .background(palette.pillActiveBg)
                        .border(0.8.dp, palette.specularBorder, CircleShape)
                        .clickable(onClick = onOpenAccount),
                    contentAlignment = Alignment.Center,
                ) {
                    if (profileInitials.isNotBlank()) {
                        Text(
                            text = profileInitials.take(1).uppercase(),
                            color = palette.textPrimary,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Bold,
                        )
                    } else {
                        Icon(
                            imageVector = Icons.Rounded.Person,
                            contentDescription = "Account and Settings",
                            tint = palette.textPrimary,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                }
            }
        } else {
            val focusRequester = remember { FocusRequester() }
            LaunchedEffect(Unit) { focusRequester.requestFocus() }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(50.dp)
                    .clip(CircleShape)
                    .background(palette.dockBg)
                    .border(1.dp, palette.activeRing, CircleShape)
                    .padding(horizontal = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                IconButton(onClick = onCloseSearch, modifier = Modifier.size(38.dp)) {
                    Icon(
                        imageVector = Icons.AutoMirrored.Rounded.ArrowBack,
                        contentDescription = "Close Search",
                        tint = palette.textPrimary,
                        modifier = Modifier.size(20.dp),
                    )
                }

                Box(modifier = Modifier.weight(1f)) {
                    if (searchQuery.isEmpty()) {
                        Text(
                            text = "Songs, artists, albums, lyrics...",
                            color = palette.textMuted,
                            fontSize = 14.5.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    BasicTextField(
                        value = searchQuery,
                        onValueChange = onSearchQueryChange,
                        singleLine = true,
                        textStyle = TextStyle(
                            color = palette.textPrimary,
                            fontSize = 15.sp,
                            fontWeight = FontWeight.Medium,
                        ),
                        cursorBrush = SolidColor(ResonaWaveMint),
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                        keyboardActions = KeyboardActions(onSearch = { onSearchSubmit() }),
                        modifier = Modifier
                            .fillMaxWidth()
                            .focusRequester(focusRequester),
                    )
                }

                if (searchQuery.isNotEmpty()) {
                    IconButton(onClick = { onSearchQueryChange("") }, modifier = Modifier.size(36.dp)) {
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = "Clear search",
                            tint = palette.textMuted,
                            modifier = Modifier.size(19.dp),
                        )
                    }
                }
            }
        }
    }
}

@Composable
fun PlayBufferOrbButton(
    isPlaying: Boolean,
    isLoadingOrBuffering: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    size: Dp = 42.dp,
    primaryWhiteStyle: Boolean = true,
) {
    val palette = currentGlassPalette()
    val bg = if (primaryWhiteStyle) palette.ctaBg else palette.pillActiveBg
    val fg = if (primaryWhiteStyle) palette.ctaFg else palette.textPrimary

    Box(
        modifier = modifier
            .size(size)
            .clip(CircleShape)
            .background(bg)
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        AnimatedContent(
            targetState = when {
                isLoadingOrBuffering -> 0
                isPlaying -> 1
                else -> 2
            },
            transitionSpec = { fadeIn(tween(140)) togetherWith fadeOut(tween(140)) },
            label = "playOrbState",
        ) { state ->
            when (state) {
                0 -> CircularProgressIndicator(
                    modifier = Modifier.size(size * 0.48f),
                    strokeWidth = 2.4.dp,
                    color = fg,
                )
                1 -> Icon(
                    imageVector = Icons.Rounded.Pause,
                    contentDescription = "Pause",
                    tint = fg,
                    modifier = Modifier.size(size * 0.56f),
                )
                else -> Icon(
                    imageVector = Icons.Rounded.PlayArrow,
                    contentDescription = "Play",
                    tint = fg,
                    modifier = Modifier.size(size * 0.58f),
                )
            }
        }
    }
}

@Composable
fun MarqueeTitleText(
    text: String,
    style: TextStyle,
    color: Color,
    modifier: Modifier = Modifier,
) {
    BoxWithConstraints(
        modifier = modifier
            .graphicsLayer(compositingStrategy = CompositingStrategy.Offscreen)
            .drawWithContent {
                drawContent()
                drawRect(
                    brush = Brush.horizontalGradient(
                        0f to Color.Transparent,
                        0.03f to Color.Black,
                        0.91f to Color.Black,
                        1f to Color.Transparent,
                    ),
                    blendMode = BlendMode.DstIn,
                )
            },
    ) {
        Text(
            text = text,
            style = style,
            color = color,
            maxLines = 1,
            softWrap = false,
            modifier = Modifier
                .padding(start = 4.dp, end = 10.dp)
                .basicMarquee(
                    iterations = Int.MAX_VALUE,
                    initialDelayMillis = 2000,
                    repeatDelayMillis = 1200,
                    spacing = MarqueeSpacing(42.dp),
                    velocity = 34.dp,
                ),
        )
    }
}

/**
 * Applies a smooth horizontal alpha fade on the left and/or right edges whenever
 * a horizontally scrollable container has more content off-screen, avoiding harsh text clips.
 */
fun Modifier.horizontalEdgeFade(
    scrollState: ScrollState,
    fadeWidth: Dp = 26.dp,
): Modifier = this
    .graphicsLayer(compositingStrategy = CompositingStrategy.Offscreen)
    .drawWithContent {
        drawContent()
        val fadePx = fadeWidth.toPx().coerceAtMost(size.width / 2f)
        if (fadePx <= 0f) return@drawWithContent
        val leftFraction = (scrollState.value / fadePx).coerceIn(0f, 1f)
        val rightRemaining = (scrollState.maxValue - scrollState.value).coerceAtLeast(0)
        val rightFraction = (rightRemaining / fadePx).coerceIn(0f, 1f)
        if (leftFraction > 0f) {
            drawRect(
                brush = Brush.horizontalGradient(
                    colors = listOf(Color.Transparent, Color.Black),
                    startX = 0f,
                    endX = fadePx * leftFraction,
                ),
                size = androidx.compose.ui.geometry.Size(fadePx * leftFraction, size.height),
                blendMode = BlendMode.DstIn,
            )
        }
        if (rightFraction > 0f) {
            val w = fadePx * rightFraction
            drawRect(
                brush = Brush.horizontalGradient(
                    colors = listOf(Color.Black, Color.Transparent),
                    startX = size.width - w,
                    endX = size.width,
                ),
                topLeft = androidx.compose.ui.geometry.Offset(size.width - w, 0f),
                size = androidx.compose.ui.geometry.Size(w, size.height),
                blendMode = BlendMode.DstIn,
            )
        }
    }

@Composable
fun SegmentedGlassTabs(
    labels: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    scrollable: Boolean = true,
) {
    val palette = currentGlassPalette()
    if (!scrollable && labels.isNotEmpty()) {
        val safeIdx = selectedIndex.coerceIn(0, labels.lastIndex)
        BoxWithConstraints(
            modifier = modifier
                .fillMaxWidth()
                .height(40.dp)
                .clip(CircleShape)
                .background(palette.pillBg)
                .border(0.8.dp, palette.subtleBorder, CircleShape)
                .padding(3.dp),
        ) {
            val slotWidth = maxWidth / labels.size
            val indicatorOffset by animateDpAsState(
                targetValue = slotWidth * safeIdx,
                animationSpec = spring(dampingRatio = 0.80f, stiffness = Spring.StiffnessMediumLow),
                label = "segPillSlide",
            )
            Box(
                modifier = Modifier
                    .offset(x = indicatorOffset)
                    .width(slotWidth)
                    .fillMaxHeight()
                    .clip(CircleShape)
                    .background(palette.ctaBg),
            )
            Row(modifier = Modifier.fillMaxSize(), verticalAlignment = Alignment.CenterVertically) {
                labels.forEachIndexed { idx, label ->
                    val selected = idx == safeIdx
                    val fg by animateColorAsState(
                        targetValue = if (selected) palette.ctaFg else palette.textMuted,
                        animationSpec = tween(180),
                        label = "tabFg",
                    )
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                            .clip(CircleShape)
                            .clickable(
                                interactionSource = remember { MutableInteractionSource() },
                                indication = null,
                                onClick = { onSelect(idx) },
                            )
                            .padding(horizontal = 4.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(
                            text = label,
                            color = fg,
                            fontSize = 12.5.sp,
                            fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }
        }
        return
    }

    val scrollState = rememberScrollState()
    val tabBounds = remember(labels.size) { mutableStateMapOf<Int, Pair<Int, Int>>() }
    var viewportWidthPx by remember { mutableIntStateOf(0) }

    LaunchedEffect(selectedIndex, tabBounds[selectedIndex], viewportWidthPx, scrollState.maxValue) {
        val (left, width) = tabBounds[selectedIndex] ?: return@LaunchedEffect
        if (viewportWidthPx <= 0 || scrollState.maxValue <= 0) return@LaunchedEffect
        val target = (left + width / 2 - viewportWidthPx / 2).coerceIn(0, scrollState.maxValue)
        if (kotlin.math.abs(scrollState.value - target) > 4) {
            scrollState.animateScrollTo(target)
        }
    }

    Box(
        modifier = modifier
            .onGloballyPositioned { viewportWidthPx = it.size.width }
            .clip(CircleShape)
            .background(palette.pillBg)
            .border(0.8.dp, palette.subtleBorder, CircleShape)
            .padding(3.dp),
    ) {
        Row(
            modifier = Modifier
                .clip(CircleShape)
                .horizontalEdgeFade(scrollState, fadeWidth = 28.dp)
                .horizontalScroll(scrollState),
            horizontalArrangement = Arrangement.spacedBy(3.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            labels.forEachIndexed { idx, label ->
                val selected = idx == selectedIndex
                val bg by animateColorAsState(
                    targetValue = if (selected) palette.ctaBg else Color.Transparent,
                    animationSpec = tween(180, easing = FastOutSlowInEasing),
                    label = "tabBg",
                )
                val fg by animateColorAsState(
                    targetValue = if (selected) palette.ctaFg else palette.textMuted,
                    animationSpec = tween(180),
                    label = "tabFg",
                )
                Box(
                    modifier = Modifier
                        .onGloballyPositioned { coords ->
                            tabBounds[idx] = coords.positionInParent().x.toInt() to coords.size.width
                        }
                        .clip(CircleShape)
                        .background(bg)
                        .clickable { onSelect(idx) }
                        .padding(horizontal = 14.dp, vertical = 7.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = label,
                        color = fg,
                        fontSize = 12.5.sp,
                        fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }
    }
}

/**
 * Clean Spotify / Apple Music mobile card: prominent rounded cover art with bold editorial text below.
 */
@Composable
fun MediaGridCard(
    card: MediaCardItem,
    networkMonitor: NetworkMonitor,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = currentGlassPalette()
    val circleArt = card.kind == "artist"
    val interaction = remember { MutableInteractionSource() }
    val pressed by interaction.collectIsPressedAsState()
    val scale by animateFloatAsState(
        targetValue = if (pressed) 0.96f else 1f,
        animationSpec = spring(dampingRatio = 0.72f, stiffness = Spring.StiffnessMedium),
        label = "mediaCardScale",
    )

    Column(
        modifier = modifier
            .scale(scale)
            .clickable(interactionSource = interaction, indication = null, onClick = onClick),
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .aspectRatio(1f),
        ) {
            ResonaArtwork(
                url = card.thumbnailUrl,
                contentDescription = card.title,
                cornerRadius = 14.dp,
                circle = circleArt,
                networkMonitor = networkMonitor,
                modifier = Modifier.fillMaxSize(),
            )
            if (com.resona.music.model.isSingleReleaseCard(card)) {
                Box(
                    modifier = Modifier
                        .align(Alignment.BottomEnd)
                        .padding(7.dp)
                        .size(28.dp)
                        .clip(CircleShape)
                        .background(Color.Black.copy(alpha = 0.68f))
                        .border(0.8.dp, Color.White.copy(alpha = 0.25f), CircleShape),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = Icons.Rounded.PlayArrow,
                        contentDescription = "Play single",
                        tint = Color.White,
                        modifier = Modifier.size(17.dp),
                    )
                }
            }
        }
        Spacer(modifier = Modifier.height(8.dp))
        Text(
            text = card.title,
            color = palette.textPrimary,
            fontSize = 13.5.sp,
            fontWeight = FontWeight.SemiBold,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        if (card.subtitle.isNotBlank()) {
            Text(
                text = card.subtitle,
                color = palette.textMuted,
                fontSize = 11.5.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

/**
 * Mobile-native clean track row: borderless high-contrast typography with active wash highlight,
 * large 54dp rounded artwork, Add-to-Queue shortcut, and overflow sheet trigger.
 */
@Composable
fun ExplicitBadge(modifier: Modifier = Modifier) {
    val palette = currentGlassPalette()
    Box(
        modifier = modifier
            .size(14.dp)
            .clip(RoundedCornerShape(3.dp))
            .background(palette.textMuted.copy(alpha = if (palette.isDark) 0.80f else 0.72f)),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = "E",
            color = if (palette.isDark) Color(0xFF0A0F1A) else Color.White,
            fontSize = 8.5.sp,
            lineHeight = 9.sp,
            fontWeight = FontWeight.Black,
            style = TextStyle(platformStyle = PlatformTextStyle(includeFontPadding = false)),
        )
    }
}

@Composable
fun TrackRowItem(
    track: TrackItem,
    isActive: Boolean,
    isBuffering: Boolean,
    networkMonitor: NetworkMonitor,
    onPlay: () -> Unit,
    onAddQueue: () -> Unit,
    onMore: () -> Unit,
    indexNumber: Int? = null,
    isQueued: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val palette = currentGlassPalette()
    val globalQueuedIds = LocalQueuedTrackIds.current
    val showQueued = isQueued || (track.videoId in globalQueuedIds)
    val activeWash = lerp(palette.cardBg, ResonaWaveMint, if (palette.isDark) 0.16f else 0.10f)
    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(if (isActive) activeWash else Color.Transparent)
            .then(
                if (isActive) Modifier.border(0.8.dp, ResonaWaveMint.copy(alpha = 0.36f), RoundedCornerShape(14.dp))
                else Modifier,
            )
            .clickable(onClick = onPlay)
            .padding(horizontal = 8.dp, vertical = 7.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (indexNumber != null) {
            Text(
                text = indexNumber.toString(),
                color = if (isActive) ResonaWaveMint else palette.textMuted,
                fontSize = 13.sp,
                fontWeight = FontWeight.Bold,
                modifier = Modifier.width(26.dp),
            )
        }
        Box(contentAlignment = Alignment.Center) {
            ResonaArtwork(
                url = track.thumbnailUrl,
                contentDescription = track.title,
                cornerRadius = 10.dp,
                networkMonitor = networkMonitor,
                modifier = Modifier.size(54.dp),
                targetSizePx = 220,
            )
            if (isActive) {
                Box(
                    modifier = Modifier
                        .size(54.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(Color.Black.copy(alpha = 0.45f)),
                    contentAlignment = Alignment.Center,
                ) {
                    if (isBuffering) {
                        CircularProgressIndicator(
                            modifier = Modifier.size(18.dp),
                            strokeWidth = 2.dp,
                            color = ResonaWaveMint,
                        )
                    } else {
                        Icon(
                            imageVector = Icons.Rounded.GraphicEq,
                            contentDescription = "Playing",
                            tint = ResonaWaveMint,
                            modifier = Modifier.size(22.dp),
                        )
                    }
                }
            }
        }
        Spacer(modifier = Modifier.width(12.dp))
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(
                    text = track.title,
                    color = if (isActive) ResonaWaveMint else palette.textPrimary,
                    fontSize = 14.5.sp,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f, fill = false),
                )
                if (!track.isOfficialMusic) {
                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(4.dp))
                            .background(palette.pillBg)
                            .padding(horizontal = 5.dp, vertical = 1.dp),
                    ) {
                        Text("Video", color = palette.textMuted, fontSize = 9.5.sp, fontWeight = FontWeight.SemiBold)
                    }
                }
            }
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(5.dp),
            ) {
                if (track.isExplicit) {
                    ExplicitBadge()
                }
                Text(
                    text = buildString {
                        append(track.artistLine())
                        track.duration?.takeIf { it.isNotBlank() }?.let { append(" · $it") }
                    },
                    color = palette.textMuted,
                    fontSize = 12.5.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }

        if (!isActive) {
            IconButton(onClick = onAddQueue, modifier = Modifier.size(36.dp)) {
                AnimatedContent(
                    targetState = showQueued,
                    transitionSpec = {
                        (scaleIn(
                            initialScale = 0.6f,
                            animationSpec = spring(dampingRatio = 0.55f, stiffness = Spring.StiffnessMedium),
                        ) + fadeIn(tween(160))).togetherWith(scaleOut(targetScale = 0.7f) + fadeOut(tween(110)))
                    },
                    label = "trackQueuedIcon",
                ) { queued ->
                    if (queued) {
                        Box(
                            modifier = Modifier
                                .size(28.dp)
                                .clip(CircleShape)
                                .background(ResonaWaveMint.copy(alpha = 0.18f))
                                .border(0.8.dp, ResonaWaveMint.copy(alpha = 0.55f), CircleShape),
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.PlaylistAddCheck,
                                contentDescription = "Queued",
                                tint = ResonaWaveMint,
                                modifier = Modifier.size(17.dp),
                            )
                        }
                    } else {
                        Icon(
                            imageVector = Icons.AutoMirrored.Rounded.PlaylistAdd,
                            contentDescription = "Add to Queue",
                            tint = palette.textMuted,
                            modifier = Modifier.size(20.dp),
                        )
                    }
                }
            }
        }
        IconButton(onClick = onMore, modifier = Modifier.size(34.dp)) {
            Icon(
                imageVector = Icons.Rounded.MoreVert,
                contentDescription = "Track options",
                tint = palette.textMuted,
                modifier = Modifier.size(19.dp),
            )
        }
    }
}
