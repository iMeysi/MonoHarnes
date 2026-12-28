package com.monoai.rust;

import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.PorterDuff;
import android.graphics.Typeface;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.os.Bundle;
import android.text.Editable;
import android.text.InputType;
import android.text.TextWatcher;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.animation.DecelerateInterpolator;
import android.widget.AdapterView;
import android.widget.ArrayAdapter;
import android.widget.Button;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.Spinner;
import android.widget.TextView;
import android.widget.Toast;

import androidx.activity.OnBackPressedCallback;
import androidx.annotation.NonNull;
import androidx.appcompat.app.AppCompatActivity;
import androidx.core.view.GravityCompat;
import androidx.core.view.WindowInsetsControllerCompat;
import androidx.drawerlayout.widget.DrawerLayout;
import androidx.recyclerview.widget.LinearLayoutManager;
import androidx.recyclerview.widget.RecyclerView;

import org.json.JSONArray;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.Iterator;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

public class MainActivity extends AppCompatActivity {

    private static final int TAB_CHAT = 0;
    private static final int TAB_HOME = 1;
    private static final int TAB_PROJECTS = 2;
    private static final int TAB_FILES = 3;
    private static final int TAB_SETTINGS = 4;

    private static final String[] PROVIDER_KEYS = {
            "nvidia", "google", "openai", "deepseek", "openrouter",
            "groq", "anthropic", "xai", "bionic", "ollama", "custom"
    };
    private static final String[] PROVIDER_LABELS = {
            "NVIDIA NIM", "Google AI", "OpenAI", "DeepSeek", "OpenRouter",
            "Groq", "Anthropic (Claude)", "xAI (Grok)", "Bionic (LM Studio)", "Ollama (Local)", "Custom API"
    };
    private static final String[] PROVIDER_URLS = {
            "https://integrate.api.nvidia.com/v1",
            "https://generativelanguage.googleapis.com/v1beta",
            "https://api.openai.com/v1",
            "https://api.deepseek.com/v1",
            "https://openrouter.ai/api/v1",
            "https://api.groq.com/openai/v1",
            "https://api.anthropic.com/v1",
            "https://api.x.ai/v1",
            "http://192.168.1.5:1234/v1",
            "http://127.0.0.1:11434/v1",
            "https://api.openai.com/v1"
    };

    // Dynamic Palette & Localization State
    private boolean darkMode = false;
    private boolean uiRtl = false;
    private int cCanvas;
    private int cCard;
    private int cSubtle;
    private int cBorder;
    private int cBorderStrong;
    private int cTextPrimary;
    private int cTextSecondary;
    private int cTextMuted;
    private final int cIndigo = Color.parseColor("#4F67FF");
    private final int cObsidian = Color.parseColor("#121620");
    private final int cCodeBg = Color.parseColor("#121620");
    private final int cCodeText = Color.parseColor("#EDF1F8");
    private int cUserBubble;
    private int cUserBubbleText;
    private int cOk;
    private int cErr;
    private int cWarn;

    private final ExecutorService executor = Executors.newSingleThreadExecutor();
    private JSONObject appState = new JSONObject();
    private boolean isBusy = false;
    private int activeTab = TAB_HOME;
    private long lastBackPressMs = 0L;

    // Chrome Views
    private DrawerLayout drawerLayout;
    private LinearLayout mainContainer;
    private LinearLayout topBar;
    private FrameLayout topLeftBtn;
    private ImageView topLeftIcon;
    private ImageView topLogoView;
    private TextView topBrandText;
    private FrameLayout topThemeBtn;
    private ImageView topThemeIcon;
    private FrameLayout topNewChatBtn;
    private ImageView topNewChatIcon;
    private LinearLayout busyBanner;
    private TextView statusBarText;
    private FrameLayout tabHost;
    private LinearLayout bottomNavBar;
    private final LinearLayout[] navTabItems = new LinearLayout[5];
    private final FrameLayout[] navIconPills = new FrameLayout[5];
    private final ImageView[] navTabIcons = new ImageView[5];
    private final TextView[] navTabLabels = new TextView[5];

    // Drawer Views
    private ScrollView drawerScroll;
    private TextView drawerBrand;
    private LinearLayout drawerSimpleChatsBox;
    private LinearLayout drawerProjectsBox;
    private LinearLayout drawerChatsBox;

    // Simple Chatbot Tab Views
    private LinearLayout simpleChatTabView;
    private ScrollView simpleWelcomeScroll;
    private LinearLayout simpleWelcomeContent;
    private RecyclerView simpleChatRecycler;
    private ChatAdapter simpleChatAdapter;
    private LinearLayout simpleComposerWrap;
    private LinearLayout simpleComposerBox;
    private EditText simpleComposerInput;
    private TextView simplePersonaChip;
    private FrameLayout simpleSendBtnWrap;
    private ImageView simpleSendBtnIcon;

    // Home Tab Views
    private LinearLayout homeTabView;
    private ScrollView homeDashboardScroll;
    private LinearLayout homeDashboardContent;
    private AuraRingView heroRingView;
    private RecyclerView chatRecycler;
    private ChatAdapter chatAdapter;
    private LinearLayout composerWrap;
    private LinearLayout composerBox;
    private EditText composerInput;
    private TextView modeChip;
    private LinearLayout diffChipBtn;
    private ImageView diffChipIcon;
    private TextView diffChipLabel;
    private FrameLayout sendBtnWrap;
    private ImageView sendBtnIcon;

    // Other Tabs
    private ScrollView projectsTabScroll;
    private LinearLayout projectsTabContent;
    private ScrollView filesTabScroll;
    private LinearLayout filesTabContent;
    private ScrollView settingsTabScroll;
    private LinearLayout settingsTabContent;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        applyPaletteValues(false);
        setContentView(buildRootLayout());
        applyThemeAndDirection();
        registerBackNavigation();
        initRustCore();
    }

    @Override
    protected void onDestroy() {
        executor.shutdownNow();
        super.onDestroy();
    }

    private String t(String en, String fa) {
        return uiRtl ? fa : en;
    }

    private boolean isPersianText(String s) {
        if (s == null) return false;
        int rtl = 0;
        int ltr = 0;
        for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            if ((c >= 0x0600 && c <= 0x06FF) || (c >= 0xFB50 && c <= 0xFEFF)) rtl++;
            else if ((c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z')) ltr++;
        }
        return rtl > 0 && rtl * 2 >= ltr;
    }

    private void registerBackNavigation() {
        getOnBackPressedDispatcher().addCallback(this, new OnBackPressedCallback(true) {
            @Override
            public void handleOnBackPressed() {
                if (drawerLayout.isDrawerOpen(GravityCompat.START)) {
                    drawerLayout.closeDrawer(GravityCompat.START);
                    return;
                }
                if (activeTab == TAB_CHAT) {
                    String activeSimpleId = appState.isNull("active_simple_chat_id") ? "" : appState.optString("active_simple_chat_id", "");
                    if (!activeSimpleId.isEmpty()) {
                        callRustAsync("{\"action\":\"new_simple_chat\"}", null);
                        return;
                    }
                    switchTab(TAB_HOME);
                    return;
                }
                if (activeTab != TAB_HOME) {
                    switchTab(TAB_HOME);
                    return;
                }
                String activeChatId = appState.isNull("active_chat_id") ? "" : appState.optString("active_chat_id", "");
                if (!activeChatId.isEmpty()) {
                    callRustAsync("{\"action\":\"new_chat\",\"exitProject\":false}", null);
                    return;
                }
                String activeProjId = appState.isNull("active_project_id") ? "" : appState.optString("active_project_id", "");
                if (!activeProjId.isEmpty()) {
                    callRustAsync("{\"action\":\"select_project\",\"projectId\":\"\"}", null);
                    return;
                }
                long now = System.currentTimeMillis();
                if (now - lastBackPressMs < 1800) {
                    finish();
                } else {
                    lastBackPressMs = now;
                    toast(t("Press back again to exit", "برای خروج دوباره دکمه بازگشت را بزنید"));
                }
            }
        });
    }

    private void applyPaletteValues(boolean dark) {
        this.darkMode = dark;
        if (!dark) {
            cCanvas = Color.parseColor("#F1F3F7");
            cCard = Color.parseColor("#FFFFFF");
            cSubtle = Color.parseColor("#E9EDF5");
            cBorder = Color.parseColor("#E2E6EE");
            cBorderStrong = Color.parseColor("#CFD6E4");
            cTextPrimary = Color.parseColor("#121620");
            cTextSecondary = Color.parseColor("#5A6272");
            cTextMuted = Color.parseColor("#9299A6");
            cUserBubble = Color.parseColor("#121620");
            cUserBubbleText = Color.parseColor("#F1F3F7");
            cOk = Color.parseColor("#16A34A");
            cErr = Color.parseColor("#DC2626");
            cWarn = Color.parseColor("#D97706");
        } else {
            cCanvas = Color.parseColor("#0B0E14");
            cCard = Color.parseColor("#141925");
            cSubtle = Color.parseColor("#1C2333");
            cBorder = Color.parseColor("#232B3E");
            cBorderStrong = Color.parseColor("#35415E");
            cTextPrimary = Color.parseColor("#F1F3F7");
            cTextSecondary = Color.parseColor("#A8B0C0");
            cTextMuted = Color.parseColor("#7A8294");
            cUserBubble = Color.parseColor("#25304A");
            cUserBubbleText = Color.parseColor("#F1F3F7");
            cOk = Color.parseColor("#4ADE80");
            cErr = Color.parseColor("#F87171");
            cWarn = Color.parseColor("#FBBF24");
        }

        getWindow().setStatusBarColor(cCanvas);
        getWindow().setNavigationBarColor(cCard);
        WindowInsetsControllerCompat insets =
                new WindowInsetsControllerCompat(getWindow(), getWindow().getDecorView());
        insets.setAppearanceLightStatusBars(!dark);
        insets.setAppearanceLightNavigationBars(!dark);
    }

    private int dp(int v) {
        return (int) TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP, v, getResources().getDisplayMetrics()
        );
    }

    private GradientDrawable roundedBg(int fill, int stroke, int radiusDp) {
        GradientDrawable gd = new GradientDrawable();
        gd.setColor(fill);
        gd.setCornerRadius(dp(radiusDp));
        if (stroke != Color.TRANSPARENT) {
            gd.setStroke(dp(1), stroke);
        }
        return gd;
    }

    private Drawable rippleRoundedBg(int fill, int stroke, int radiusDp) {
        GradientDrawable content = roundedBg(fill, stroke, radiusDp);
        int rippleColor = darkMode ? Color.argb(45, 255, 255, 255) : Color.argb(32, 79, 103, 255);
        return new RippleDrawable(ColorStateList.valueOf(rippleColor), content, content);
    }

    private void attachPressScale(View v) {
        v.setOnTouchListener((view, event) -> {
            if (event.getAction() == MotionEvent.ACTION_DOWN) {
                view.animate().scaleX(0.96f).scaleY(0.96f).setDuration(90).start();
            } else if (event.getAction() == MotionEvent.ACTION_UP || event.getAction() == MotionEvent.ACTION_CANCEL) {
                view.animate().scaleX(1f).scaleY(1f).setDuration(140)
                        .setInterpolator(new DecelerateInterpolator()).start();
            }
            return false;
        });
    }

    private FrameLayout makeCircleIconButton(int drawableRes, int sizeDp, int iconDp) {
        FrameLayout wrap = new FrameLayout(this);
        wrap.setClickable(true);
        wrap.setFocusable(true);
        ImageView iv = new ImageView(this);
        iv.setImageResource(drawableRes);
        FrameLayout.LayoutParams lp = new FrameLayout.LayoutParams(dp(iconDp), dp(iconDp));
        lp.gravity = Gravity.CENTER;
        wrap.addView(iv, lp);
        wrap.setLayoutParams(new LinearLayout.LayoutParams(dp(sizeDp), dp(sizeDp)));
        attachPressScale(wrap);
        return wrap;
    }

    private View buildRootLayout() {
        drawerLayout = new DrawerLayout(this);
        drawerLayout.setFitsSystemWindows(true);

        mainContainer = new LinearLayout(this);
        mainContainer.setOrientation(LinearLayout.VERTICAL);
        drawerLayout.addView(mainContainer, new DrawerLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        // 1. TOP BAR (Contextual Menu / Back + MonoAI Logo + Theme + New Chat)
        topBar = new LinearLayout(this);
        topBar.setOrientation(LinearLayout.HORIZONTAL);
        topBar.setGravity(Gravity.CENTER_VERTICAL);
        topBar.setPadding(dp(14), dp(10), dp(14), dp(10));

        topLeftBtn = makeCircleIconButton(R.drawable.ic_menu, 36, 19);
        topLeftIcon = (ImageView) topLeftBtn.getChildAt(0);
        topLeftBtn.setOnClickListener(v -> handleTopLeftClick());
        topBar.addView(topLeftBtn);

        LinearLayout brandGroup = new LinearLayout(this);
        brandGroup.setOrientation(LinearLayout.HORIZONTAL);
        brandGroup.setGravity(Gravity.CENTER_VERTICAL);
        brandGroup.setPadding(dp(10), 0, dp(10), 0);
        brandGroup.setOnClickListener(v -> switchTab(TAB_HOME));

        topLogoView = new ImageView(this);
        topLogoView.setImageResource(R.drawable.ic_mono_logo);
        LinearLayout.LayoutParams logoLp = new LinearLayout.LayoutParams(dp(24), dp(24));
        logoLp.setMarginEnd(dp(7));
        brandGroup.addView(topLogoView, logoLp);

        topBrandText = new TextView(this);
        topBrandText.setText("monoai");
        topBrandText.setTextSize(19f);
        topBrandText.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        brandGroup.addView(topBrandText);

        topBar.addView(brandGroup, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        topThemeBtn = makeCircleIconButton(R.drawable.ic_theme, 36, 18);
        topThemeIcon = (ImageView) topThemeBtn.getChildAt(0);
        topThemeBtn.setOnClickListener(v -> toggleTheme());
        LinearLayout.LayoutParams thLp = (LinearLayout.LayoutParams) topThemeBtn.getLayoutParams();
        thLp.setMarginEnd(dp(8));
        topBar.addView(topThemeBtn, thLp);

        topNewChatBtn = makeCircleIconButton(R.drawable.ic_plus, 36, 18);
        topNewChatIcon = (ImageView) topNewChatBtn.getChildAt(0);
        topNewChatBtn.setOnClickListener(v -> {
            if (activeTab == TAB_CHAT) {
                callRustAsync("{\"action\":\"new_simple_chat\"}", null);
            } else {
                callRustAsync("{\"action\":\"new_chat\",\"exitProject\":false}", null);
                switchTab(TAB_HOME);
            }
        });
        topBar.addView(topNewChatBtn);

        mainContainer.addView(topBar, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        // Animated Busy Banner
        busyBanner = new LinearLayout(this);
        busyBanner.setVisibility(View.GONE);
        busyBanner.setGravity(Gravity.CENTER_VERTICAL);
        busyBanner.setPadding(dp(16), dp(7), dp(16), dp(7));
        statusBarText = new TextView(this);
        statusBarText.setTextSize(12.2f);
        statusBarText.setTypeface(Typeface.DEFAULT_BOLD);
        busyBanner.addView(statusBarText);
        mainContainer.addView(busyBanner);

        // 2. TAB HOST
        tabHost = new FrameLayout(this);
        mainContainer.addView(tabHost, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        ));

        // TAB 0: SIMPLE CHATBOT (Clean, Fast, Everyday Conversation)
        simpleChatTabView = new LinearLayout(this);
        simpleChatTabView.setOrientation(LinearLayout.VERTICAL);
        simpleChatTabView.setVisibility(View.GONE);

        simpleWelcomeScroll = new ScrollView(this);
        simpleWelcomeContent = new LinearLayout(this);
        simpleWelcomeContent.setOrientation(LinearLayout.VERTICAL);
        simpleWelcomeContent.setPadding(dp(16), dp(8), dp(16), dp(14));
        simpleWelcomeScroll.addView(simpleWelcomeContent);
        simpleChatTabView.addView(simpleWelcomeScroll, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        ));

        simpleChatRecycler = new RecyclerView(this);
        simpleChatRecycler.setVisibility(View.GONE);
        LinearLayoutManager slm = new LinearLayoutManager(this);
        slm.setStackFromEnd(true);
        simpleChatRecycler.setLayoutManager(slm);
        simpleChatAdapter = new ChatAdapter();
        simpleChatRecycler.setAdapter(simpleChatAdapter);
        simpleChatTabView.addView(simpleChatRecycler, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        ));

        simpleComposerWrap = new LinearLayout(this);
        simpleComposerWrap.setOrientation(LinearLayout.VERTICAL);
        simpleComposerWrap.setPadding(dp(14), dp(6), dp(14), dp(10));

        simpleComposerBox = new LinearLayout(this);
        simpleComposerBox.setOrientation(LinearLayout.VERTICAL);
        simpleComposerBox.setPadding(dp(14), dp(10), dp(12), dp(10));

        simpleComposerInput = new EditText(this);
        simpleComposerInput.setTextSize(14.5f);
        simpleComposerInput.setBackground(null);
        simpleComposerInput.setMaxLines(4);
        simpleComposerInput.setTextDirection(View.TEXT_DIRECTION_ANY_RTL);
        simpleComposerBox.addView(simpleComposerInput, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        LinearLayout sCompRow = new LinearLayout(this);
        sCompRow.setOrientation(LinearLayout.HORIZONTAL);
        sCompRow.setGravity(Gravity.CENTER_VERTICAL);
        sCompRow.setPadding(0, dp(8), 0, 0);

        simplePersonaChip = new TextView(this);
        simplePersonaChip.setText("General ▾");
        simplePersonaChip.setTextSize(12f);
        simplePersonaChip.setTypeface(Typeface.DEFAULT_BOLD);
        simplePersonaChip.setPadding(dp(12), dp(6), dp(12), dp(6));
        simplePersonaChip.setOnClickListener(v -> cycleSimplePersona());
        attachPressScale(simplePersonaChip);
        sCompRow.addView(simplePersonaChip);

        sCompRow.addView(new View(this), new LinearLayout.LayoutParams(0, 1, 1f));

        simpleSendBtnWrap = makeCircleIconButton(R.drawable.ic_send, 38, 19);
        simpleSendBtnIcon = (ImageView) simpleSendBtnWrap.getChildAt(0);
        simpleSendBtnWrap.setOnClickListener(v -> sendSimplePrompt());
        sCompRow.addView(simpleSendBtnWrap);

        simpleComposerBox.addView(sCompRow);
        simpleComposerWrap.addView(simpleComposerBox);
        simpleChatTabView.addView(simpleComposerWrap);

        tabHost.addView(simpleChatTabView, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        // TAB 1: HARNESS HOME (Dashboard + Chat + Floating Pill Composer)
        homeTabView = new LinearLayout(this);
        homeTabView.setOrientation(LinearLayout.VERTICAL);

        homeDashboardScroll = new ScrollView(this);
        homeDashboardContent = new LinearLayout(this);
        homeDashboardContent.setOrientation(LinearLayout.VERTICAL);
        homeDashboardContent.setPadding(dp(16), dp(4), dp(16), dp(14));
        homeDashboardScroll.addView(homeDashboardContent);
        homeTabView.addView(homeDashboardScroll, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        ));

        chatRecycler = new RecyclerView(this);
        chatRecycler.setVisibility(View.GONE);
        LinearLayoutManager lm = new LinearLayoutManager(this);
        lm.setStackFromEnd(true);
        chatRecycler.setLayoutManager(lm);
        chatAdapter = new ChatAdapter();
        chatRecycler.setAdapter(chatAdapter);
        homeTabView.addView(chatRecycler, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        ));

        // Floating Minimal Composer
        composerWrap = new LinearLayout(this);
        composerWrap.setOrientation(LinearLayout.VERTICAL);
        composerWrap.setPadding(dp(14), dp(6), dp(14), dp(10));

        composerBox = new LinearLayout(this);
        composerBox.setOrientation(LinearLayout.VERTICAL);
        composerBox.setPadding(dp(14), dp(10), dp(12), dp(10));

        composerInput = new EditText(this);
        composerInput.setTextSize(14.5f);
        composerInput.setBackground(null);
        composerInput.setMaxLines(4);
        composerInput.setTextDirection(View.TEXT_DIRECTION_ANY_RTL);
        composerBox.addView(composerInput, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        LinearLayout composerRow = new LinearLayout(this);
        composerRow.setOrientation(LinearLayout.HORIZONTAL);
        composerRow.setGravity(Gravity.CENTER_VERTICAL);
        composerRow.setPadding(0, dp(8), 0, 0);

        modeChip = new TextView(this);
        modeChip.setText("Agent ▾");
        modeChip.setTextSize(12f);
        modeChip.setTypeface(Typeface.DEFAULT_BOLD);
        modeChip.setPadding(dp(12), dp(6), dp(12), dp(6));
        modeChip.setOnClickListener(v -> cycleHarnessMode());
        attachPressScale(modeChip);
        composerRow.addView(modeChip);

        diffChipBtn = new LinearLayout(this);
        diffChipBtn.setOrientation(LinearLayout.HORIZONTAL);
        diffChipBtn.setGravity(Gravity.CENTER_VERTICAL);
        diffChipBtn.setPadding(dp(10), dp(6), dp(12), dp(6));
        diffChipIcon = new ImageView(this);
        diffChipIcon.setImageResource(R.drawable.ic_diff);
        LinearLayout.LayoutParams diLp = new LinearLayout.LayoutParams(dp(14), dp(14));
        diLp.setMarginEnd(dp(5));
        diffChipBtn.addView(diffChipIcon, diLp);
        diffChipLabel = new TextView(this);
        diffChipLabel.setText("Diff");
        diffChipLabel.setTextSize(12f);
        diffChipBtn.addView(diffChipLabel);
        diffChipBtn.setOnClickListener(v -> openDiffDialog());
        attachPressScale(diffChipBtn);
        LinearLayout.LayoutParams dLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        dLp.setMarginStart(dp(6));
        composerRow.addView(diffChipBtn, dLp);

        composerRow.addView(new View(this), new LinearLayout.LayoutParams(0, 1, 1f));

        sendBtnWrap = makeCircleIconButton(R.drawable.ic_send, 38, 19);
        sendBtnIcon = (ImageView) sendBtnWrap.getChildAt(0);
        sendBtnWrap.setOnClickListener(v -> sendCurrentPrompt());
        composerRow.addView(sendBtnWrap);

        composerBox.addView(composerRow);
        composerWrap.addView(composerBox);
        homeTabView.addView(composerWrap);

        tabHost.addView(homeTabView, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        // TAB 1: PROJECTS & CHATS
        projectsTabScroll = new ScrollView(this);
        projectsTabScroll.setVisibility(View.GONE);
        projectsTabContent = new LinearLayout(this);
        projectsTabContent.setOrientation(LinearLayout.VERTICAL);
        projectsTabContent.setPadding(dp(16), dp(8), dp(16), dp(20));
        projectsTabScroll.addView(projectsTabContent);
        tabHost.addView(projectsTabScroll, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        // TAB 2: FILES & MONO.MD
        filesTabScroll = new ScrollView(this);
        filesTabScroll.setVisibility(View.GONE);
        filesTabContent = new LinearLayout(this);
        filesTabContent.setOrientation(LinearLayout.VERTICAL);
        filesTabContent.setPadding(dp(16), dp(8), dp(16), dp(20));
        filesTabScroll.addView(filesTabContent);
        tabHost.addView(filesTabScroll, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        // TAB 3: SETTINGS
        settingsTabScroll = new ScrollView(this);
        settingsTabScroll.setVisibility(View.GONE);
        settingsTabContent = new LinearLayout(this);
        settingsTabContent.setOrientation(LinearLayout.VERTICAL);
        settingsTabContent.setPadding(dp(16), dp(8), dp(16), dp(24));
        settingsTabScroll.addView(settingsTabContent);
        tabHost.addView(settingsTabScroll, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        // 3. POLISHED 4-TAB BOTTOM NAVIGATION BAR WITH VECTOR ICONS & ACTIVE PILL
        bottomNavBar = new LinearLayout(this);
        bottomNavBar.setOrientation(LinearLayout.HORIZONTAL);
        bottomNavBar.setPadding(dp(10), dp(7), dp(10), dp(9));
        int[] tabIcons = {
                R.drawable.ic_tab_chat,
                R.drawable.ic_tab_home,
                R.drawable.ic_tab_spaces,
                R.drawable.ic_tab_files,
                R.drawable.ic_tab_settings
        };
        for (int i = 0; i < 5; i++) {
            final int tabIdx = i;
            LinearLayout item = new LinearLayout(this);
            item.setOrientation(LinearLayout.VERTICAL);
            item.setGravity(Gravity.CENTER);
            item.setClickable(true);
            item.setPadding(dp(4), dp(2), dp(4), dp(2));
            item.setOnClickListener(v -> switchTab(tabIdx));
            attachPressScale(item);

            FrameLayout iconPill = new FrameLayout(this);
            ImageView iv = new ImageView(this);
            iv.setImageResource(tabIcons[i]);
            FrameLayout.LayoutParams ilp = new FrameLayout.LayoutParams(dp(20), dp(20));
            ilp.gravity = Gravity.CENTER;
            iconPill.addView(iv, ilp);
            item.addView(iconPill, new LinearLayout.LayoutParams(dp(48), dp(28)));

            TextView lbl = new TextView(this);
            lbl.setTextSize(10.8f);
            lbl.setGravity(Gravity.CENTER);
            lbl.setPadding(0, dp(2), 0, 0);
            item.addView(lbl);

            navTabItems[i] = item;
            navIconPills[i] = iconPill;
            navTabIcons[i] = iv;
            navTabLabels[i] = lbl;
            bottomNavBar.addView(item, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        }
        mainContainer.addView(bottomNavBar, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        // 4. LEFT/START DRAWER
        drawerScroll = new ScrollView(this);
        DrawerLayout.LayoutParams dlp = new DrawerLayout.LayoutParams(dp(292), ViewGroup.LayoutParams.MATCH_PARENT);
        dlp.gravity = GravityCompat.START;
        drawerLayout.addView(drawerScroll, dlp);

        LinearLayout drawerContent = new LinearLayout(this);
        drawerContent.setOrientation(LinearLayout.VERTICAL);
        drawerContent.setPadding(dp(16), dp(20), dp(16), dp(22));
        drawerScroll.addView(drawerContent);

        drawerBrand = new TextView(this);
        drawerBrand.setText("monoai");
        drawerBrand.setTextSize(21f);
        drawerBrand.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        drawerContent.addView(drawerBrand);

        drawerSimpleChatsBox = new LinearLayout(this);
        drawerSimpleChatsBox.setOrientation(LinearLayout.VERTICAL);
        drawerSimpleChatsBox.setPadding(0, dp(14), 0, dp(10));
        drawerContent.addView(drawerSimpleChatsBox);

        drawerProjectsBox = new LinearLayout(this);
        drawerProjectsBox.setOrientation(LinearLayout.VERTICAL);
        drawerProjectsBox.setPadding(0, dp(14), 0, dp(12));
        drawerContent.addView(drawerProjectsBox);

        drawerChatsBox = new LinearLayout(this);
        drawerChatsBox.setOrientation(LinearLayout.VERTICAL);
        drawerContent.addView(drawerChatsBox);

        return drawerLayout;
    }

    private void handleTopLeftClick() {
        if (activeTab == TAB_CHAT) {
            String activeSimpleId = appState.isNull("active_simple_chat_id") ? "" : appState.optString("active_simple_chat_id", "");
            if (!activeSimpleId.isEmpty()) {
                callRustAsync("{\"action\":\"new_simple_chat\"}", null);
            } else {
                drawerLayout.openDrawer(GravityCompat.START);
            }
            return;
        }
        String activeChatId = appState.isNull("active_chat_id") ? "" : appState.optString("active_chat_id", "");
        if (activeTab != TAB_HOME) {
            switchTab(TAB_HOME);
        } else if (!activeChatId.isEmpty()) {
            callRustAsync("{\"action\":\"new_chat\",\"exitProject\":false}", null);
        } else {
            drawerLayout.openDrawer(GravityCompat.START);
        }
    }

    private void applyThemeAndDirection() {
        int dir = uiRtl ? View.LAYOUT_DIRECTION_RTL : View.LAYOUT_DIRECTION_LTR;
        drawerLayout.setLayoutDirection(dir);
        mainContainer.setLayoutDirection(dir);

        drawerLayout.setBackgroundColor(cCanvas);
        mainContainer.setBackgroundColor(cCanvas);
        topBar.setBackgroundColor(cCanvas);

        boolean hasActiveSimple = !(appState.isNull("active_simple_chat_id") || appState.optString("active_simple_chat_id", "").isEmpty());
        boolean hasActiveHarness = !(appState.isNull("active_chat_id") || appState.optString("active_chat_id", "").isEmpty());
        boolean showBack = (activeTab == TAB_CHAT && hasActiveSimple)
                || (activeTab == TAB_HOME && hasActiveHarness)
                || (activeTab != TAB_HOME && activeTab != TAB_CHAT);
        topLeftIcon.setImageResource(showBack ? R.drawable.ic_back : R.drawable.ic_menu);
        topLeftIcon.setRotation(showBack && uiRtl ? 180f : 0f);
        topLeftIcon.setColorFilter(cTextPrimary, PorterDuff.Mode.SRC_IN);
        topLeftBtn.setBackground(rippleRoundedBg(cCard, cBorder, 18));

        topLogoView.setColorFilter(cTextPrimary, PorterDuff.Mode.SRC_IN);
        topBrandText.setTextColor(cTextPrimary);

        topThemeIcon.setColorFilter(cTextPrimary, PorterDuff.Mode.SRC_IN);
        topThemeBtn.setBackground(rippleRoundedBg(cCard, cBorder, 18));

        topNewChatIcon.setColorFilter(Color.WHITE, PorterDuff.Mode.SRC_IN);
        topNewChatBtn.setBackground(rippleRoundedBg(cObsidian, Color.TRANSPARENT, 18));

        busyBanner.setBackgroundColor(cSubtle);
        statusBarText.setTextColor(cIndigo);

        chatRecycler.setBackgroundColor(cCanvas);
        composerWrap.setBackgroundColor(cCanvas);
        composerBox.setBackground(roundedBg(cCard, cBorderStrong, 22));
        composerInput.setTextColor(cTextPrimary);
        composerInput.setHintTextColor(cTextMuted);
        composerInput.setHint(t(
                "Ask monoai to plan, build, patch, or /fix...",
                "از مونو بخواه کد بزنه، بررسی کنه یا /plan و /fix رو تایپ کن..."
        ));

        modeChip.setTextColor(cIndigo);
        modeChip.setBackground(rippleRoundedBg(cSubtle, cBorder, 12));
        diffChipBtn.setBackground(rippleRoundedBg(cSubtle, cBorder, 12));
        diffChipIcon.setColorFilter(cTextSecondary, PorterDuff.Mode.SRC_IN);
        diffChipLabel.setTextColor(cTextSecondary);
        diffChipLabel.setText(t("Diff", "تغییرات"));

        sendBtnWrap.setBackground(rippleRoundedBg(cIndigo, Color.TRANSPARENT, 19));
        sendBtnIcon.setColorFilter(Color.WHITE, PorterDuff.Mode.SRC_IN);

        bottomNavBar.setBackground(roundedBg(cCard, cBorder, 0));
        drawerScroll.setBackgroundColor(cCard);
        drawerBrand.setTextColor(cTextPrimary);

        simpleChatRecycler.setBackgroundColor(cCanvas);
        simpleComposerWrap.setBackgroundColor(cCanvas);
        simpleComposerBox.setBackground(roundedBg(cCard, cBorderStrong, 22));
        simpleComposerInput.setTextColor(cTextPrimary);
        simpleComposerInput.setHintTextColor(cTextMuted);
        simpleComposerInput.setHint(t("Message monoai...", "پیام خود را بنویسید..."));
        simplePersonaChip.setTextColor(cIndigo);
        simplePersonaChip.setBackground(rippleRoundedBg(cSubtle, cBorder, 12));
        simpleSendBtnWrap.setBackground(rippleRoundedBg(cIndigo, Color.TRANSPARENT, 19));
        simpleSendBtnIcon.setColorFilter(Color.WHITE, PorterDuff.Mode.SRC_IN);

        String[] labels = {
                t("Chat", "چت ساده"),
                t("Harness", "هارنس"),
                t("Spaces", "پروژه‌ها"),
                t("Files", "فایل‌ها"),
                t("Settings", "تنظیمات")
        };
        int activePillColor = darkMode ? Color.argb(46, 79, 103, 255) : Color.argb(26, 79, 103, 255);
        for (int i = 0; i < 5; i++) {
            boolean active = (i == activeTab);
            navTabLabels[i].setText(labels[i]);
            navTabLabels[i].setTextColor(active ? cIndigo : cTextMuted);
            navTabLabels[i].setTypeface(Typeface.DEFAULT, active ? Typeface.BOLD : Typeface.NORMAL);
            navTabIcons[i].setColorFilter(active ? cIndigo : cTextMuted, PorterDuff.Mode.SRC_IN);
            navIconPills[i].setBackground(active ? roundedBg(activePillColor, Color.TRANSPARENT, 14) : null);
        }
    }

    private void switchTab(int tabIdx) {
        if (activeTab == tabIdx) {
            applyThemeAndDirection();
            return;
        }
        activeTab = tabIdx;
        View[] views = {simpleChatTabView, homeTabView, projectsTabScroll, filesTabScroll, settingsTabScroll};
        for (int i = 0; i < 5; i++) {
            if (i == tabIdx) {
                views[i].setVisibility(View.VISIBLE);
                views[i].setAlpha(0f);
                views[i].setTranslationY(dp(12));
                views[i].animate().alpha(1f).translationY(0f).setDuration(190)
                        .setInterpolator(new DecelerateInterpolator()).start();
            } else {
                views[i].setVisibility(View.GONE);
            }
        }
        applyThemeAndDirection();
        if (tabIdx == TAB_CHAT) renderSimpleChatTab();
        else if (tabIdx == TAB_HOME) renderHomeTab();
        else if (tabIdx == TAB_PROJECTS) renderProjectsTab();
        else if (tabIdx == TAB_FILES) renderFilesTab();
        else if (tabIdx == TAB_SETTINGS) renderSettingsTab();
    }

    private void toggleTheme() {
        boolean next = !darkMode;
        applyPaletteValues(next);
        applyThemeAndDirection();
        refreshAllUI();
        saveBoolSetting("darkMode", next);
    }

    private void saveBoolSetting(String key, boolean val) {
        try {
            JSONObject r = new JSONObject();
            r.put("action", "save_settings");
            r.put(key, val);
            callRustAsync(r.toString(), null);
        } catch (Exception ignored) {}
    }

    private void initRustCore() {
        try {
            JSONObject req = new JSONObject();
            req.put("action", "init");
            req.put("dataDir", getFilesDir().getAbsolutePath());
            callRustAsync(req.toString(), null);
        } catch (Exception e) {
            toast("Init failed: " + e.getMessage());
        }
    }

    private interface RpcCallback {
        void onDone(JSONObject resp);
    }

    private void callRustAsync(String reqJson, RpcCallback cb) {
        executor.execute(() -> {
            try {
                String raw = RustBridge.dispatch(reqJson);
                JSONObject resp = new JSONObject(raw);
                runOnUiThread(() -> {
                    if (resp.has("state")) {
                        JSONObject st = resp.optJSONObject("state");
                        if (st != null) {
                            appState = st;
                            JSONObject s = appState.optJSONObject("settings");
                            if (s != null) {
                                boolean savedDark = s.optBoolean("dark_mode", false);
                                boolean savedRtl = s.optBoolean("ui_rtl", false);
                                if (savedDark != darkMode) {
                                    applyPaletteValues(savedDark);
                                }
                                uiRtl = savedRtl;
                            }
                            applyThemeAndDirection();
                            refreshAllUI();
                        }
                    }
                    if (cb != null) cb.onDone(resp);
                });
            } catch (Exception e) {
                runOnUiThread(() -> toast("Rust Core Error: " + e.getMessage()));
            }
        });
    }

    private void refreshAllUI() {
        if (appState == null) return;
        JSONObject settings = appState.optJSONObject("settings");
        if (settings != null) {
            String mode = settings.optString("harness_mode", "agent");
            modeChip.setText(capitalize(mode) + " ▾");
        }
        if (settings != null) {
            String persona = settings.optString("simple_persona", "general");
            simplePersonaChip.setText(personaLabelFor(persona) + " ▾");
        }
        renderDrawer();
        renderSimpleChatTab();
        renderHomeTab();
        if (activeTab == TAB_PROJECTS) renderProjectsTab();
        else if (activeTab == TAB_FILES) renderFilesTab();
        else if (activeTab == TAB_SETTINGS) renderSettingsTab();
    }

    private String personaLabelFor(String key) {
        if ("concise".equals(key)) return t("Concise", "کوتاه");
        if ("creative".equals(key)) return t("Creative", "خلاق");
        if ("tutor".equals(key)) return t("Tutor", "معلم");
        return t("General", "عمومی");
    }

    private void cycleSimplePersona() {
        String[] keys = {"general", "concise", "creative", "tutor"};
        String cur = appState.optJSONObject("settings") != null
                ? appState.optJSONObject("settings").optString("simple_persona", "general")
                : "general";
        int nextIdx = 0;
        for (int i = 0; i < keys.length; i++) {
            if (keys[i].equals(cur)) { nextIdx = (i + 1) % keys.length; break; }
        }
        try {
            JSONObject r = new JSONObject();
            r.put("action", "save_settings");
            r.put("simplePersona", keys[nextIdx]);
            callRustAsync(r.toString(), null);
        } catch (Exception ignored) {}
    }

    private void sendSimplePrompt() {
        if (isBusy) return;
        String text = simpleComposerInput.getText().toString().trim();
        if (text.isEmpty()) return;
        simpleComposerInput.setText("");
        isBusy = true;
        simpleSendBtnWrap.setEnabled(false);
        simpleSendBtnWrap.setAlpha(0.55f);
        statusBarText.setText(t("monoai is replying...", "مونو در حال پاسخ‌گویی..."));
        busyBanner.setVisibility(View.VISIBLE);

        try {
            JSONObject r = new JSONObject();
            r.put("action", "send_simple_message");
            r.put("text", text);
            callRustAsync(r.toString(), resp -> {
                isBusy = false;
                simpleSendBtnWrap.setEnabled(true);
                simpleSendBtnWrap.setAlpha(1f);
                busyBanner.setVisibility(View.GONE);
                if (!resp.optBoolean("ok", false)) {
                    toast("Error: " + resp.optString("error", "Unknown error"));
                }
            });
        } catch (Exception e) {
            isBusy = false;
            simpleSendBtnWrap.setEnabled(true);
            simpleSendBtnWrap.setAlpha(1f);
            busyBanner.setVisibility(View.GONE);
            toast(e.getMessage());
        }
    }

    private void renderSimpleChatTab() {
        String activeId = appState.isNull("active_simple_chat_id") ? "" : appState.optString("active_simple_chat_id", "");
        JSONArray chats = appState.optJSONArray("simple_chats");
        List<JSONObject> msgs = new ArrayList<>();
        if (chats != null && !activeId.isEmpty()) {
            for (int i = 0; i < chats.length(); i++) {
                JSONObject c = chats.optJSONObject(i);
                if (c != null && activeId.equals(c.optString("id"))) {
                    JSONArray arr = c.optJSONArray("messages");
                    if (arr != null) {
                        for (int k = 0; k < arr.length(); k++) {
                            JSONObject m = arr.optJSONObject(k);
                            if (m != null) msgs.add(m);
                        }
                    }
                    break;
                }
            }
        }

        if (msgs.isEmpty()) {
            simpleWelcomeScroll.setVisibility(View.VISIBLE);
            simpleChatRecycler.setVisibility(View.GONE);
            renderSimpleWelcome();
        } else {
            simpleWelcomeScroll.setVisibility(View.GONE);
            simpleChatRecycler.setVisibility(View.VISIBLE);
            simpleChatAdapter.setMessages(msgs);
            simpleChatRecycler.scrollToPosition(msgs.size() - 1);
        }
    }

    private void renderSimpleWelcome() {
        simpleWelcomeContent.removeAllViews();

        LinearLayout hero = new LinearLayout(this);
        hero.setOrientation(LinearLayout.VERTICAL);
        hero.setGravity(Gravity.CENTER_HORIZONTAL);
        hero.setPadding(0, dp(22), 0, dp(16));

        FrameLayout badge = new FrameLayout(this);
        badge.setBackground(roundedBg(cObsidian, Color.TRANSPARENT, 26));
        ImageView iv = new ImageView(this);
        iv.setImageResource(R.drawable.ic_mono_logo);
        iv.setColorFilter(Color.parseColor("#F1F3F7"), PorterDuff.Mode.SRC_IN);
        FrameLayout.LayoutParams ilp = new FrameLayout.LayoutParams(dp(30), dp(30));
        ilp.gravity = Gravity.CENTER;
        badge.addView(iv, ilp);
        hero.addView(badge, new LinearLayout.LayoutParams(dp(54), dp(54)));

        TextView title = new TextView(this);
        title.setText(t("How can I help today?", "چطور می‌تونم کمکت کنم؟"));
        title.setTextColor(cTextPrimary);
        title.setTextSize(22f);
        title.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        title.setGravity(Gravity.CENTER);
        title.setPadding(0, dp(14), 0, dp(4));
        hero.addView(title);

        TextView sub = new TextView(this);
        sub.setText(t("Fast, clean everyday chat — zero coding clutter.", "چت‌بات ساده، سریع و خلوت برای گفتگوهای روزمره."));
        sub.setTextColor(cTextMuted);
        sub.setTextSize(13f);
        sub.setGravity(Gravity.CENTER);
        hero.addView(sub);
        simpleWelcomeContent.addView(hero);

        LinearLayout starterCard = makeCardContainer();
        TextView sHead = new TextView(this);
        sHead.setText(t("Quick Starters", "شروع سریع"));
        sHead.setTextColor(cTextPrimary);
        sHead.setTextSize(13.8f);
        sHead.setTypeface(Typeface.DEFAULT_BOLD);
        sHead.setPadding(0, 0, 0, dp(8));
        starterCard.addView(sHead);

        String[][] starters = {
                {t("Explain a concept simply", "یه مفهوم رو خیلی ساده توضیح بده"), t("Explain a complex topic simply with an intuitive analogy.", "یک موضوع علمی یا ریاضی رو خیلی ساده و با مثال روزمره توضیح بده.")},
                {t("Translate & polish text", "متن رو روان ترجمه و ویرایش کن"), t("Help me translate and polish a paragraph naturally.", "می‌خوام یک متن رو خیلی طبیعی و روان ترجمه و ویرایش کنی.")},
                {t("Summarize key points", "نکات کلیدی یک متن رو خلاصه کن"), t("Summarize the main takeaways of the text I share next.", "متنی که الان می‌فرستم رو در ۵ نکته کلیدی خلاصه کن.")},
                {t("Brainstorm fresh ideas", "چند ایده خلاقانه پیشنهاد بده"), t("Give me 5 fresh, practical ideas for my next project.", "۵ ایده جدید و کاربردی برای آخر هفته به من پیشنهاد بده.")}
        };
        for (int i = 0; i < starters.length; i++) {
            final String prompt = starters[i][1];
            TextView row = new TextView(this);
            row.setText(starters[i][0]);
            row.setTextColor(cTextPrimary);
            row.setTextSize(13.2f);
            row.setPadding(dp(12), dp(10), dp(12), dp(10));
            row.setBackground(rippleRoundedBg(cSubtle, cBorder, 12));
            attachPressScale(row);
            row.setOnClickListener(v -> {
                simpleComposerInput.setText(prompt);
                sendSimplePrompt();
            });
            LinearLayout.LayoutParams rlp = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
            );
            rlp.setMargins(0, i == 0 ? 0 : dp(6), 0, 0);
            starterCard.addView(row, rlp);
        }
        simpleWelcomeContent.addView(starterCard);

        JSONArray sChats = appState.optJSONArray("simple_chats");
        if (sChats != null && sChats.length() > 0) {
            TextView recHead = new TextView(this);
            recHead.setText(t("Recent Simple Chats", "گفتگوهای ساده اخیر"));
            recHead.setTextColor(cTextPrimary);
            recHead.setTextSize(14.5f);
            recHead.setTypeface(Typeface.DEFAULT_BOLD);
            recHead.setPadding(dp(2), dp(16), 0, dp(8));
            simpleWelcomeContent.addView(recHead);

            LinearLayout listCard = makeCardContainer();
            for (int i = 0; i < sChats.length(); i++) {
                JSONObject c = sChats.optJSONObject(i);
                if (c == null) continue;
                final String cid = c.optString("id");
                final String ctitle = c.optString("title", "Chat");

                LinearLayout row = new LinearLayout(this);
                row.setGravity(Gravity.CENTER_VERTICAL);
                row.setPadding(dp(4), dp(7), dp(4), dp(7));

                TextView tv = new TextView(this);
                tv.setText(ctitle);
                tv.setTextColor(cTextPrimary);
                tv.setTextSize(13.8f);
                tv.setSingleLine(true);
                tv.setTextDirection(isPersianText(ctitle) ? View.TEXT_DIRECTION_RTL : View.TEXT_DIRECTION_ANY_RTL);
                tv.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_simple_chat");
                        r.put("chatId", cid);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                });
                row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                FrameLayout ren = makeCircleIconButton(R.drawable.ic_edit, 30, 15);
                ((ImageView) ren.getChildAt(0)).setColorFilter(cTextMuted, PorterDuff.Mode.SRC_IN);
                ren.setOnClickListener(v -> openRenameSimpleChatDialog(cid, ctitle));
                row.addView(ren);

                FrameLayout del = makeCircleIconButton(R.drawable.ic_trash, 30, 15);
                ((ImageView) del.getChildAt(0)).setColorFilter(cErr, PorterDuff.Mode.SRC_IN);
                del.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "delete_simple_chat");
                        r.put("chatId", cid);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                });
                row.addView(del);
                listCard.addView(row);
            }
            simpleWelcomeContent.addView(listCard);
        }
    }

    private void openRenameSimpleChatDialog(String cid, String curTitle) {
        EditText ed = makeInput(curTitle, t("Chat title", "عنوان گفتگو"));
        new AlertDialog.Builder(this)
                .setTitle(t("Rename Chat", "تغییر نام گفتگو"))
                .setView(ed)
                .setPositiveButton(t("Rename", "تغییر نام"), (d, w) -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "rename_simple_chat");
                        r.put("chatId", cid);
                        r.put("title", ed.getText().toString().trim());
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                })
                .setNegativeButton(t("Cancel", "انصراف"), null)
                .show();
    }

    private void renderHomeTab() {
        String activeChatId = appState.isNull("active_chat_id") ? "" : appState.optString("active_chat_id", "");
        JSONArray chats = appState.optJSONArray("chats");
        List<JSONObject> msgs = new ArrayList<>();
        if (chats != null && !activeChatId.isEmpty()) {
            for (int i = 0; i < chats.length(); i++) {
                JSONObject c = chats.optJSONObject(i);
                if (c != null && activeChatId.equals(c.optString("id"))) {
                    JSONArray arr = c.optJSONArray("messages");
                    if (arr != null) {
                        for (int k = 0; k < arr.length(); k++) {
                            JSONObject m = arr.optJSONObject(k);
                            if (m != null) msgs.add(m);
                        }
                    }
                    break;
                }
            }
        }

        if (msgs.isEmpty()) {
            homeDashboardScroll.setVisibility(View.VISIBLE);
            chatRecycler.setVisibility(View.GONE);
            renderHomeDashboardCards();
        } else {
            homeDashboardScroll.setVisibility(View.GONE);
            chatRecycler.setVisibility(View.VISIBLE);
            chatAdapter.setMessages(msgs);
            chatRecycler.scrollToPosition(msgs.size() - 1);
        }
    }

    private void renderHomeDashboardCards() {
        homeDashboardContent.removeAllViews();

        JSONObject settings = appState.optJSONObject("settings");
        String provKey = settings != null ? settings.optString("provider", "nvidia") : "nvidia";
        String provName = providerLabelFor(provKey);
        boolean hasKey = settings != null && (!settings.optString("api_key", "").isEmpty()
                || "bionic".equals(provKey) || "ollama".equals(provKey));

        JSONObject scope = getActiveScopeJson();
        JSONObject files = scope != null ? scope.optJSONObject("files") : null;
        int fileCount = files != null ? files.length() : 0;
        String activeProjId = appState.isNull("active_project_id") ? "" : appState.optString("active_project_id", "");
        String scopeTitle = !activeProjId.isEmpty() && scope != null
                ? scope.optString("name", "Project")
                : t("Good day, monoai.", "روز بخیر، مونو.");

        TextView greet = new TextView(this);
        greet.setText(scopeTitle);
        greet.setTextColor(cTextPrimary);
        greet.setTextSize(24f);
        greet.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        homeDashboardContent.addView(greet);

        TextView sub = new TextView(this);
        sub.setText(provName + "  ·  " + fileCount + " " + t("files", "فایل") + "  ·  " + t("Zero CORS", "بدون CORS"));
        sub.setTextColor(cTextMuted);
        sub.setTextSize(12.8f);
        sub.setPadding(0, dp(3), 0, dp(16));
        homeDashboardContent.addView(sub);

        // Card 1: Current Flow Card with Animated AuraRingView!
        LinearLayout heroCard = makeCardContainer();
        TextView cardHead = new TextView(this);
        cardHead.setText(t("Current Flow", "وضعیت فعلی هارنس"));
        cardHead.setTextColor(cTextPrimary);
        cardHead.setTextSize(14.5f);
        cardHead.setTypeface(Typeface.DEFAULT_BOLD);
        heroCard.addView(cardHead);

        LinearLayout ringHolder = new LinearLayout(this);
        ringHolder.setGravity(Gravity.CENTER);
        ringHolder.setPadding(0, dp(10), 0, dp(10));
        heroRingView = new AuraRingView(this);
        heroRingView.setColors(cSubtle, cTextPrimary, cIndigo, cTextPrimary, cTextMuted);
        heroRingView.setGauge(
                hasKey ? 0.92f : 0.42f,
                hasKey ? "92%" : "42%",
                hasKey ? t("Flow", "آماده") : t("Set Key", "کلید API")
        );
        heroRingView.setSpinning(isBusy);
        heroRingView.setOnClickListener(v -> {
            if (!hasKey) switchTab(TAB_SETTINGS);
        });
        ringHolder.addView(heroRingView);
        heroCard.addView(ringHolder);

        // 3 Aura Preset Mood Pills
        LinearLayout pillRow = new LinearLayout(this);
        pillRow.setOrientation(LinearLayout.HORIZONTAL);
        pillRow.setGravity(Gravity.CENTER);
        String[][] pills = {
                {t("Deep Build", "کدنویسی عمیق"), "Create a clean, modular implementation in the workspace with error handling."},
                {t("Plan First", "طراحی نقشه"), "/plan Analyze workspace and design a clean architecture"},
                {t("Strict Audit", "بررسی دقیق"), "/review Audit all workspace files for bugs and edge cases"}
        };
        for (String[] p : pills) {
            TextView chip = new TextView(this);
            chip.setText(p[0]);
            chip.setTextColor(cTextPrimary);
            chip.setTextSize(11.8f);
            chip.setPadding(dp(12), dp(7), dp(12), dp(7));
            chip.setBackground(rippleRoundedBg(cSubtle, cBorder, 16));
            attachPressScale(chip);
            chip.setOnClickListener(v -> {
                composerInput.setText(p[1]);
                sendCurrentPrompt();
            });
            LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
            );
            clp.setMargins(dp(4), 0, dp(4), 0);
            pillRow.addView(chip, clp);
        }
        heroCard.addView(pillRow);
        homeDashboardContent.addView(heroCard);

        // Card 2: Smart Spaces (2-Column Project Cards with Animated AuraToggleSwitch!)
        TextView spTitle = new TextView(this);
        spTitle.setText(t("Smart Spaces", "پروژه‌های هوشمند"));
        spTitle.setTextColor(cTextPrimary);
        spTitle.setTextSize(14.5f);
        spTitle.setTypeface(Typeface.DEFAULT_BOLD);
        spTitle.setPadding(dp(2), dp(16), 0, dp(8));
        homeDashboardContent.addView(spTitle);

        JSONArray projects = appState.optJSONArray("projects");
        LinearLayout gridRow = new LinearLayout(this);
        gridRow.setOrientation(LinearLayout.HORIZONTAL);
        if (projects != null) {
            int maxShow = Math.min(projects.length(), 2);
            for (int i = 0; i < maxShow; i++) {
                JSONObject p = projects.optJSONObject(i);
                if (p == null) continue;
                final String pid = p.optString("id");
                boolean isActive = pid.equals(activeProjId);

                LinearLayout tile = makeCardContainer();
                tile.setBackground(rippleRoundedBg(cCard, isActive ? cIndigo : cBorder, 18));
                attachPressScale(tile);

                LinearLayout tileTop = new LinearLayout(this);
                tileTop.setGravity(Gravity.CENTER_VERTICAL);
                ImageView starIv = new ImageView(this);
                starIv.setImageResource(p.optBoolean("starred") ? R.drawable.ic_star_filled : R.drawable.ic_star);
                starIv.setColorFilter(p.optBoolean("starred") ? cIndigo : cTextMuted, PorterDuff.Mode.SRC_IN);
                tileTop.addView(starIv, new LinearLayout.LayoutParams(dp(18), dp(18)));
                tileTop.addView(new View(this), new LinearLayout.LayoutParams(0, 1, 1f));

                AuraToggleSwitch sw = new AuraToggleSwitch(this);
                sw.setTrackColors(cIndigo, cBorderStrong);
                sw.setChecked(isActive, false);
                sw.setOnCheckedChangeListener(checked -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_project");
                        r.put("projectId", checked ? pid : "");
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                });
                tileTop.addView(sw);
                tile.addView(tileTop);

                TextView tName = new TextView(this);
                tName.setText(p.optString("name", "Project"));
                tName.setTextColor(cTextPrimary);
                tName.setTextSize(13.8f);
                tName.setTypeface(Typeface.DEFAULT_BOLD);
                tName.setSingleLine(true);
                tName.setPadding(0, dp(10), 0, dp(2));
                tile.addView(tName);

                JSONObject pf = p.optJSONObject("files");
                int fc = pf != null ? pf.length() : 0;
                TextView tSub = new TextView(this);
                tSub.setText((isActive ? t("● Active", "● فعال") : t("○ Idle", "○ آماده")) + " · " + fc + " " + t("files", "فایل"));
                tSub.setTextColor(isActive ? cIndigo : cTextMuted);
                tSub.setTextSize(11.5f);
                tile.addView(tSub);

                tile.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_project");
                        r.put("projectId", pid);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                });

                LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
                tlp.setMarginStart(i == 0 ? 0 : dp(5));
                tlp.setMarginEnd(i == 0 ? dp(5) : 0);
                gridRow.addView(tile, tlp);
            }
        }
        homeDashboardContent.addView(gridRow);
    }

    private void renderProjectsTab() {
        projectsTabContent.removeAllViews();

        LinearLayout header = new LinearLayout(this);
        header.setGravity(Gravity.CENTER_VERTICAL);
        TextView h = new TextView(this);
        h.setText(t("Projects & Chats", "پروژه‌ها و گفتگوها"));
        h.setTextColor(cTextPrimary);
        h.setTextSize(22f);
        h.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        header.addView(h, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        Button addP = makeAccentButton(t("+ New Project", "+ پروژه جدید"));
        addP.setOnClickListener(v -> openProjectDialog(null));
        header.addView(addP);
        projectsTabContent.addView(header);

        String activeProjId = appState.isNull("active_project_id") ? "" : appState.optString("active_project_id", "");
        JSONArray projects = appState.optJSONArray("projects");
        if (projects != null) {
            for (int i = 0; i < projects.length(); i++) {
                JSONObject p = projects.optJSONObject(i);
                if (p == null) continue;
                final String pid = p.optString("id");
                final String pname = p.optString("name", "Project");
                boolean active = pid.equals(activeProjId);

                LinearLayout card = makeCardContainer();
                if (active) card.setBackground(roundedBg(cCard, cIndigo, 18));
                LinearLayout top = new LinearLayout(this);
                top.setGravity(Gravity.CENTER_VERTICAL);

                FrameLayout starBtn = makeCircleIconButton(
                        p.optBoolean("starred") ? R.drawable.ic_star_filled : R.drawable.ic_star, 30, 16
                );
                ((ImageView) starBtn.getChildAt(0)).setColorFilter(
                        p.optBoolean("starred") ? cIndigo : cTextMuted, PorterDuff.Mode.SRC_IN
                );
                starBtn.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "star_project");
                        r.put("projectId", pid);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                });
                top.addView(starBtn);

                TextView title = new TextView(this);
                title.setText(pname);
                title.setTextColor(cTextPrimary);
                title.setTextSize(15f);
                title.setTypeface(Typeface.DEFAULT_BOLD);
                title.setPadding(dp(6), 0, dp(6), 0);
                title.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_project");
                        r.put("projectId", pid);
                        callRustAsync(r.toString(), null);
                        switchTab(TAB_HOME);
                    } catch (Exception ignored) {}
                });
                top.addView(title, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                FrameLayout editBtn = makeCircleIconButton(R.drawable.ic_edit, 30, 15);
                ((ImageView) editBtn.getChildAt(0)).setColorFilter(cTextSecondary, PorterDuff.Mode.SRC_IN);
                editBtn.setOnClickListener(v -> openProjectDialog(p));
                top.addView(editBtn);

                FrameLayout delBtn = makeCircleIconButton(R.drawable.ic_trash, 30, 15);
                ((ImageView) delBtn.getChildAt(0)).setColorFilter(cErr, PorterDuff.Mode.SRC_IN);
                delBtn.setOnClickListener(v -> confirmDeleteProject(pid, pname));
                top.addView(delBtn);

                card.addView(top);

                TextView desc = new TextView(this);
                desc.setText(p.optString("desc", t("Isolated workspace with MONO.md and checkpoints.", "فضای پروژه ایزوله همراه با MONO.md و چک‌پوینت.")));
                desc.setTextColor(cTextSecondary);
                desc.setTextSize(12.5f);
                desc.setPadding(dp(6), dp(4), dp(6), 0);
                card.addView(desc);

                LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                );
                clp.setMargins(0, dp(10), 0, 0);
                projectsTabContent.addView(card, clp);
            }
        }

        // Chats List Card
        TextView chHead = new TextView(this);
        chHead.setText(t("All Chats", "همه گفتگوها"));
        chHead.setTextColor(cTextPrimary);
        chHead.setTextSize(16f);
        chHead.setTypeface(Typeface.DEFAULT_BOLD);
        chHead.setPadding(0, dp(18), 0, dp(8));
        projectsTabContent.addView(chHead);

        JSONArray chats = appState.optJSONArray("chats");
        if (chats != null && chats.length() > 0) {
            LinearLayout listCard = makeCardContainer();
            for (int i = 0; i < chats.length(); i++) {
                JSONObject c = chats.optJSONObject(i);
                if (c == null) continue;
                final String cid = c.optString("id");
                final String ctitle = c.optString("title", "Chat");

                LinearLayout row = new LinearLayout(this);
                row.setGravity(Gravity.CENTER_VERTICAL);
                row.setPadding(dp(4), dp(7), dp(4), dp(7));

                TextView tv = new TextView(this);
                tv.setText(ctitle);
                tv.setTextColor(cTextPrimary);
                tv.setTextSize(13.8f);
                tv.setSingleLine(true);
                tv.setTextDirection(isPersianText(ctitle) ? View.TEXT_DIRECTION_RTL : View.TEXT_DIRECTION_ANY_RTL);
                tv.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_chat");
                        r.put("chatId", cid);
                        callRustAsync(r.toString(), null);
                        switchTab(TAB_HOME);
                    } catch (Exception ignored) {}
                });
                row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                FrameLayout renBtn = makeCircleIconButton(R.drawable.ic_edit, 30, 15);
                ((ImageView) renBtn.getChildAt(0)).setColorFilter(cTextMuted, PorterDuff.Mode.SRC_IN);
                renBtn.setOnClickListener(v -> openRenameChatDialog(cid, ctitle));
                row.addView(renBtn);

                FrameLayout delBtn = makeCircleIconButton(R.drawable.ic_trash, 30, 15);
                ((ImageView) delBtn.getChildAt(0)).setColorFilter(cErr, PorterDuff.Mode.SRC_IN);
                delBtn.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "delete_chat");
                        r.put("chatId", cid);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                });
                row.addView(delBtn);
                listCard.addView(row);
            }
            projectsTabContent.addView(listCard);
        } else {
            TextView empty = new TextView(this);
            empty.setText(t("No saved chats yet.", "هنوز گفتگویی ذخیره نشده است."));
            empty.setTextColor(cTextMuted);
            empty.setTextSize(13f);
            projectsTabContent.addView(empty);
        }
    }

    private void renderFilesTab() {
        filesTabContent.removeAllViews();
        JSONObject scope = getActiveScopeJson();
        JSONObject files = scope != null ? scope.optJSONObject("files") : new JSONObject();
        if (files == null) files = new JSONObject();

        LinearLayout header = new LinearLayout(this);
        header.setGravity(Gravity.CENTER_VERTICAL);
        TextView h = new TextView(this);
        h.setText(t("Workspace & MONO.md", "فایل‌ها و قوانین MONO.md"));
        h.setTextColor(cTextPrimary);
        h.setTextSize(21f);
        h.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        header.addView(h, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        Button newF = makeAccentButton(t("+ File", "+ فایل"));
        newF.setOnClickListener(v -> openFileEditorDialog("module.rs", ""));
        header.addView(newF);
        filesTabContent.addView(header);

        // MONO.md Card
        LinearLayout monoCard = makeCardContainer();
        TextView mlbl = new TextView(this);
        mlbl.setText(t("MONO.md (Project Rules)", "MONO.md (قوانین پروژه)"));
        mlbl.setTextColor(cTextPrimary);
        mlbl.setTextSize(14f);
        mlbl.setTypeface(Typeface.DEFAULT_BOLD);
        monoCard.addView(mlbl);

        EditText instrEd = makeInput(scope != null ? scope.optString("instructions", "") : "", t("Define coding rules...", "قوانین کدنویسی پروژه را بنویسید..."));
        instrEd.setSingleLine(false);
        instrEd.setMinLines(3);
        monoCard.addView(instrEd);

        Button saveMono = makeAccentButton(t("Save MONO.md", "ذخیره MONO.md"));
        saveMono.setOnClickListener(v -> {
            try {
                JSONObject r = new JSONObject();
                r.put("action", "update_knowledge");
                r.put("instructions", instrEd.getText().toString());
                r.put("notes", scope != null ? scope.optString("notes", "") : "");
                callRustAsync(r.toString(), null);
                toast(t("MONO.md saved", "MONO.md ذخیره شد"));
            } catch (Exception ignored) {}
        });
        monoCard.addView(saveMono);

        LinearLayout.LayoutParams mLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        mLp.setMargins(0, dp(12), 0, dp(12));
        filesTabContent.addView(monoCard, mLp);

        // Files List Card
        LinearLayout filesCard = makeCardContainer();
        TextView flbl = new TextView(this);
        flbl.setText(t("Files", "فایل‌ها") + " (" + files.length() + ")");
        flbl.setTextColor(cTextPrimary);
        flbl.setTextSize(14f);
        flbl.setTypeface(Typeface.DEFAULT_BOLD);
        flbl.setPadding(0, 0, 0, dp(6));
        filesCard.addView(flbl);

        Iterator<String> it = files.keys();
        while (it.hasNext()) {
            final String fname = it.next();
            final String fbody = files.optString(fname, "");
            LinearLayout row = new LinearLayout(this);
            row.setGravity(Gravity.CENTER_VERTICAL);
            row.setPadding(dp(12), dp(8), dp(8), dp(8));
            row.setBackground(rippleRoundedBg(cSubtle, cBorder, 12));
            attachPressScale(row);

            TextView tv = new TextView(this);
            tv.setText(fname);
            tv.setTextColor(cTextPrimary);
            tv.setTypeface(Typeface.MONOSPACE);
            tv.setTextSize(12.5f);
            tv.setOnClickListener(v -> openFileEditorDialog(fname, fbody));
            row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

            FrameLayout delBtn = makeCircleIconButton(R.drawable.ic_trash, 28, 15);
            ((ImageView) delBtn.getChildAt(0)).setColorFilter(cErr, PorterDuff.Mode.SRC_IN);
            delBtn.setOnClickListener(v -> {
                try {
                    JSONObject r = new JSONObject();
                    r.put("action", "delete_file");
                    r.put("path", fname);
                    callRustAsync(r.toString(), null);
                    toast("Deleted " + fname);
                } catch (Exception ignored) {}
            });
            row.addView(delBtn);

            LinearLayout.LayoutParams rlp = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
            );
            rlp.setMargins(0, dp(6), 0, 0);
            filesCard.addView(row, rlp);
        }
        filesTabContent.addView(filesCard);
    }

    private void renderSettingsTab() {
        settingsTabContent.removeAllViews();
        JSONObject s = appState.optJSONObject("settings");
        if (s == null) s = new JSONObject();

        TextView h = new TextView(this);
        h.setText(t("Settings", "تنظیمات"));
        h.setTextColor(cTextPrimary);
        h.setTextSize(22f);
        h.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        h.setPadding(0, 0, 0, dp(12));
        settingsTabContent.addView(h);

        // Card 1: Appearance & Persian RTL Toggle Switches
        LinearLayout appCard = makeCardContainer();
        appCard.addView(makeToggleRow(
                t("Obsidian Dark Theme", "تم تاریک ابسیدین"),
                darkMode,
                checked -> toggleTheme()
        ));
        appCard.addView(makeDivider());
        appCard.addView(makeToggleRow(
                t("Persian RTL Interface (فارسی)", "رابط کاربری فارسی (راست‌چین)"),
                uiRtl,
                checked -> {
                    uiRtl = checked;
                    applyThemeAndDirection();
                    refreshAllUI();
                    saveBoolSetting("uiRtl", checked);
                }
        ));
        settingsTabContent.addView(appCard);

        // Card 2: Provider & API Connection
        LinearLayout apiCard = makeCardContainer();
        LinearLayout.LayoutParams cardMargin = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        cardMargin.setMargins(0, dp(12), 0, 0);

        apiCard.addView(makeFieldLabel(t("Provider (Native Rust TLS — Zero CORS)", "سرویس‌دهنده (هسته Rust — بدون CORS)")));
        Spinner provSpinner = new Spinner(this);
        ArrayAdapter<String> adapter = new ArrayAdapter<>(this, android.R.layout.simple_spinner_dropdown_item, PROVIDER_LABELS);
        provSpinner.setAdapter(adapter);
        String curProv = s.optString("provider", "nvidia");
        int selIdx = 0;
        for (int i = 0; i < PROVIDER_KEYS.length; i++) {
            if (PROVIDER_KEYS[i].equals(curProv)) { selIdx = i; break; }
        }
        provSpinner.setSelection(selIdx);
        apiCard.addView(provSpinner);

        apiCard.addView(makeFieldLabel(t("API Key (auto-detects nvapi-, AIza, sk-or-)", "کلید API (تشخیص خودکار کلید)")));
        EditText keyInput = makeInput(s.optString("api_key", ""), "Paste API key...");
        keyInput.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD);
        apiCard.addView(keyInput);

        apiCard.addView(makeFieldLabel(t("Base URL", "آدرس سرور (Base URL)")));
        EditText urlInput = makeInput(s.optString("base_url", PROVIDER_URLS[selIdx]), "https://...");
        apiCard.addView(urlInput);

        apiCard.addView(makeFieldLabel(t("Backend Model ID (optional)", "شناسه مدل دلخواه (اختیاری)")));
        EditText modelInput = makeInput(s.optString("custom_model", ""), "e.g., qwen/qwen2.5-coder-32b-instruct");
        apiCard.addView(modelInput);

        provSpinner.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener() {
            boolean first = true;
            @Override
            public void onItemSelected(AdapterView<?> parent, View view, int pos, long id) {
                if (first) { first = false; return; }
                urlInput.setText(PROVIDER_URLS[pos]);
            }
            @Override
            public void onNothingSelected(AdapterView<?> parent) {}
        });

        keyInput.addTextChangedListener(new TextWatcher() {
            @Override public void beforeTextChanged(CharSequence cs, int a, int b, int c) {}
            @Override public void onTextChanged(CharSequence cs, int a, int b, int c) {}
            @Override
            public void afterTextChanged(Editable e) {
                String k = e.toString().trim();
                String det = null;
                if (k.startsWith("nvapi-")) det = "nvidia";
                else if (k.startsWith("AIza")) det = "google";
                else if (k.startsWith("sk-or-")) det = "openrouter";
                else if (k.startsWith("gsk_")) det = "groq";
                else if (k.startsWith("sk-ant-")) det = "anthropic";
                else if (k.startsWith("xai-")) det = "xai";
                if (det != null) {
                    for (int i = 0; i < PROVIDER_KEYS.length; i++) {
                        if (PROVIDER_KEYS[i].equals(det) && provSpinner.getSelectedItemPosition() != i) {
                            provSpinner.setSelection(i);
                            urlInput.setText(PROVIDER_URLS[i]);
                            break;
                        }
                    }
                }
            }
        });

        TextView testStatus = new TextView(this);
        testStatus.setTextColor(cTextSecondary);
        testStatus.setTextSize(12f);
        testStatus.setPadding(0, dp(8), 0, dp(4));

        LinearLayout modelsBox = new LinearLayout(this);
        modelsBox.setOrientation(LinearLayout.VERTICAL);

        LinearLayout btnRow = new LinearLayout(this);
        btnRow.setOrientation(LinearLayout.HORIZONTAL);
        btnRow.setPadding(0, dp(10), 0, 0);

        Button testBtn = makeSecondaryButton(t("Fetch Models", "تست و دریافت مدل"));
        testBtn.setOnClickListener(v -> {
            testStatus.setText(t("Connecting via Rust TLS...", "در حال اتصال با هسته Rust..."));
            testStatus.setTextColor(cWarn);
            modelsBox.removeAllViews();
            try {
                int idx = provSpinner.getSelectedItemPosition();
                JSONObject req = new JSONObject();
                req.put("action", "fetch_models");
                req.put("provider", PROVIDER_KEYS[idx]);
                req.put("apiKey", keyInput.getText().toString().trim());
                req.put("baseUrl", urlInput.getText().toString().trim());
                callRustAsync(req.toString(), resp -> {
                    if (resp.optBoolean("ok", false)) {
                        JSONArray arr = resp.optJSONArray("models");
                        int len = arr != null ? arr.length() : 0;
                        testStatus.setText("✓ " + t("Connected! Tap a model:", "متصل شد! یک مدل انتخاب کنید:") + " (" + len + ")");
                        testStatus.setTextColor(cOk);
                        if (arr != null) {
                            for (int i = 0; i < Math.min(len, 16); i++) {
                                final String mId = arr.optString(i);
                                TextView chip = new TextView(this);
                                chip.setText(mId);
                                chip.setTextColor(cTextPrimary);
                                chip.setTextSize(12f);
                                chip.setTypeface(Typeface.MONOSPACE);
                                chip.setPadding(dp(10), dp(7), dp(10), dp(7));
                                chip.setBackground(rippleRoundedBg(cSubtle, cBorder, 10));
                                chip.setOnClickListener(cv -> {
                                    modelInput.setText(mId);
                                    toast("Selected " + mId);
                                });
                                LinearLayout.LayoutParams mlp = new LinearLayout.LayoutParams(
                                        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                                );
                                mlp.setMargins(0, dp(4), 0, 0);
                                modelsBox.addView(chip, mlp);
                            }
                        }
                    } else {
                        testStatus.setText("Failed: " + resp.optString("error", "Unknown error"));
                        testStatus.setTextColor(cErr);
                    }
                });
            } catch (Exception ignored) {}
        });
        btnRow.addView(testBtn, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        Button saveBtn = makeAccentButton(t("Save", "ذخیره"));
        saveBtn.setOnClickListener(v -> {
            try {
                int idx = provSpinner.getSelectedItemPosition();
                JSONObject r = new JSONObject();
                r.put("action", "save_settings");
                r.put("provider", PROVIDER_KEYS[idx]);
                r.put("apiKey", keyInput.getText().toString().trim());
                r.put("baseUrl", urlInput.getText().toString().trim());
                r.put("customModel", modelInput.getText().toString().trim());
                callRustAsync(r.toString(), null);
                toast(t("Settings saved", "تنظیمات ذخیره شد"));
            } catch (Exception ignored) {}
        });
        LinearLayout.LayoutParams sLp = new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        sLp.setMarginStart(dp(8));
        btnRow.addView(saveBtn, sLp);

        apiCard.addView(btnRow);
        apiCard.addView(testStatus);
        apiCard.addView(modelsBox);
        settingsTabContent.addView(apiCard, cardMargin);

        // Card 3: Aura-style Steppers (Max Agent Steps & Temperature — like "- 21.5°C +"!)
        LinearLayout tuneCard = makeCardContainer();
        int curSteps = s.optInt("max_steps", 8);
        double curTemp = s.optDouble("temperature", 0.3);

        tuneCard.addView(makeStepperRow(
                t("Max Agent Steps", "حداکثر مراحل ایجنت"),
                String.valueOf(curSteps),
                () -> {
                    int nxt = Math.max(1, curSteps - 1);
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "save_settings");
                        r.put("maxSteps", nxt);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                },
                () -> {
                    int nxt = Math.min(15, curSteps + 1);
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "save_settings");
                        r.put("maxSteps", nxt);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                }
        ));
        tuneCard.addView(makeDivider());
        tuneCard.addView(makeStepperRow(
                t("Temperature", "دمای خلاقیت"),
                String.format(Locale.US, "%.1f", curTemp),
                () -> {
                    double nxt = Math.max(0.0, Math.round((curTemp - 0.1) * 10.0) / 10.0);
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "save_settings");
                        r.put("temperature", nxt);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                },
                () -> {
                    double nxt = Math.min(1.2, Math.round((curTemp + 0.1) * 10.0) / 10.0);
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "save_settings");
                        r.put("temperature", nxt);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                }
        ));
        LinearLayout.LayoutParams tMargin = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        tMargin.setMargins(0, dp(12), 0, 0);
        settingsTabContent.addView(tuneCard, tMargin);

        // Card 4: Active Plugins & Harness Controls (Aura "Active Devices" Toggle List!)
        LinearLayout plugCard = makeCardContainer();
        TextView pHead = new TextView(this);
        pHead.setText(t("Active Harness Plugins", "پلاگین‌ها و کنترل‌های فعال"));
        pHead.setTextColor(cTextPrimary);
        pHead.setTextSize(14f);
        pHead.setTypeface(Typeface.DEFAULT_BOLD);
        pHead.setPadding(0, 0, 0, dp(6));
        plugCard.addView(pHead);

        plugCard.addView(makeToggleRow(t("Auto-Run Edits", "اجرای خودکار ویرایش‌ها"), s.optBoolean("auto_run", true), v -> saveBoolSetting("autoRun", v)));
        plugCard.addView(makeDivider());
        plugCard.addView(makeToggleRow(t("Thinking Process", "نمایش فرایند تفکر"), s.optBoolean("thinking", true), v -> saveBoolSetting("thinking", v)));
        plugCard.addView(makeDivider());
        plugCard.addView(makeToggleRow(t("Clean Architecture Enforcer", "معماری تمیز و ماژولار"), s.optBoolean("strict_arch_plugin", true), v -> saveBoolSetting("strictArch", v)));
        plugCard.addView(makeDivider());
        plugCard.addView(makeToggleRow(t("Security & Bug Guard", "محافظ امنیت و باگ"), s.optBoolean("security_plugin", true), v -> saveBoolSetting("security", v)));
        plugCard.addView(makeDivider());
        plugCard.addView(makeToggleRow(t("Persian / English Bilingual", "دوزبانه روان فارسی و انگلیسی"), s.optBoolean("bilingual_plugin", true), v -> saveBoolSetting("bilingual", v)));
        plugCard.addView(makeDivider());
        plugCard.addView(makeToggleRow(t("Math & Algorithm Rigor", "دقت ریاضی و الگوریتمی"), s.optBoolean("math_plugin", false), v -> saveBoolSetting("math", v)));

        LinearLayout.LayoutParams pMargin = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        pMargin.setMargins(0, dp(12), 0, 0);
        settingsTabContent.addView(plugCard, pMargin);
    }

    private LinearLayout makeToggleRow(String label, boolean checked, AuraToggleSwitch.OnCheckedChangeListener onChange) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(0, dp(7), 0, dp(7));

        TextView tv = new TextView(this);
        tv.setText(label);
        tv.setTextColor(cTextPrimary);
        tv.setTextSize(13.6f);
        row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        AuraToggleSwitch sw = new AuraToggleSwitch(this);
        sw.setTrackColors(cIndigo, cBorderStrong);
        sw.setChecked(checked, false);
        sw.setOnCheckedChangeListener(onChange);
        row.addView(sw);
        return row;
    }

    private LinearLayout makeStepperRow(String label, String valText, Runnable onDec, Runnable onInc) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(0, dp(7), 0, dp(7));

        TextView tv = new TextView(this);
        tv.setText(label);
        tv.setTextColor(cTextPrimary);
        tv.setTextSize(13.6f);
        row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        TextView minus = new TextView(this);
        minus.setText("−");
        minus.setTextColor(cTextPrimary);
        minus.setTextSize(16f);
        minus.setGravity(Gravity.CENTER);
        minus.setBackground(rippleRoundedBg(cSubtle, cBorder, 16));
        minus.setOnClickListener(v -> onDec.run());
        attachPressScale(minus);
        row.addView(minus, new LinearLayout.LayoutParams(dp(32), dp(32)));

        TextView val = new TextView(this);
        val.setText(valText);
        val.setTextColor(cTextPrimary);
        val.setTextSize(15f);
        val.setTypeface(Typeface.DEFAULT_BOLD);
        val.setGravity(Gravity.CENTER);
        val.setPadding(dp(14), 0, dp(14), 0);
        row.addView(val);

        TextView plus = new TextView(this);
        plus.setText("+");
        plus.setTextColor(cTextPrimary);
        plus.setTextSize(16f);
        plus.setGravity(Gravity.CENTER);
        plus.setBackground(rippleRoundedBg(cSubtle, cBorder, 16));
        plus.setOnClickListener(v -> onInc.run());
        attachPressScale(plus);
        row.addView(plus, new LinearLayout.LayoutParams(dp(32), dp(32)));

        return row;
    }

    private View makeDivider() {
        View d = new View(this);
        d.setBackgroundColor(cBorder);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(1));
        lp.setMargins(0, dp(3), 0, dp(3));
        d.setLayoutParams(lp);
        return d;
    }

    private void renderDrawer() {
        drawerSimpleChatsBox.removeAllViews();
        drawerProjectsBox.removeAllViews();
        drawerChatsBox.removeAllViews();

        TextView sHead = new TextView(this);
        sHead.setText(t("SIMPLE CHATS", "چت‌های ساده"));
        sHead.setTextColor(cTextMuted);
        sHead.setTextSize(11f);
        sHead.setTypeface(Typeface.DEFAULT_BOLD);
        drawerSimpleChatsBox.addView(sHead);

        String activeSimpleId = appState.isNull("active_simple_chat_id") ? "" : appState.optString("active_simple_chat_id", "");
        JSONArray sChats = appState.optJSONArray("simple_chats");
        if (sChats != null && sChats.length() > 0) {
            for (int i = 0; i < Math.min(sChats.length(), 8); i++) {
                JSONObject c = sChats.optJSONObject(i);
                if (c == null) continue;
                final String cid = c.optString("id");
                boolean active = (activeTab == TAB_CHAT) && cid.equals(activeSimpleId);
                LinearLayout row = new LinearLayout(this);
                row.setGravity(Gravity.CENTER_VERTICAL);
                row.setPadding(dp(10), dp(6), dp(4), dp(6));
                row.setBackground(rippleRoundedBg(active ? cSubtle : Color.TRANSPARENT, Color.TRANSPARENT, 10));

                TextView tv = new TextView(this);
                tv.setText(c.optString("title", "Simple Chat"));
                tv.setTextColor(active ? cIndigo : cTextSecondary);
                tv.setTextSize(13f);
                tv.setSingleLine(true);
                tv.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_simple_chat");
                        r.put("chatId", cid);
                        callRustAsync(r.toString(), null);
                        drawerLayout.closeDrawer(GravityCompat.START);
                        switchTab(TAB_CHAT);
                    } catch (Exception ignored) {}
                });
                row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                FrameLayout del = makeCircleIconButton(R.drawable.ic_trash, 28, 14);
                ((ImageView) del.getChildAt(0)).setColorFilter(cErr, PorterDuff.Mode.SRC_IN);
                del.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "delete_simple_chat");
                        r.put("chatId", cid);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                });
                row.addView(del);
                drawerSimpleChatsBox.addView(row);
            }
        } else {
            TextView newSimpleLink = new TextView(this);
            newSimpleLink.setText(t("+ Open Simple Chat", "+ شروع چت ساده"));
            newSimpleLink.setTextColor(cIndigo);
            newSimpleLink.setTextSize(13f);
            newSimpleLink.setPadding(dp(10), dp(7), dp(10), dp(7));
            newSimpleLink.setOnClickListener(v -> {
                drawerLayout.closeDrawer(GravityCompat.START);
                switchTab(TAB_CHAT);
            });
            drawerSimpleChatsBox.addView(newSimpleLink);
        }

        TextView pHead = new TextView(this);
        pHead.setText(t("PROJECTS", "پروژه‌ها"));
        pHead.setTextColor(cTextMuted);
        pHead.setTextSize(11f);
        pHead.setTypeface(Typeface.DEFAULT_BOLD);
        drawerProjectsBox.addView(pHead);

        String activeProjId = appState.isNull("active_project_id") ? "" : appState.optString("active_project_id", "");
        JSONArray projects = appState.optJSONArray("projects");
        if (projects != null) {
            for (int i = 0; i < projects.length(); i++) {
                JSONObject p = projects.optJSONObject(i);
                if (p == null) continue;
                final String pid = p.optString("id");
                boolean active = pid.equals(activeProjId);
                TextView tv = new TextView(this);
                tv.setText(p.optString("name", "Project"));
                tv.setTextColor(active ? cIndigo : cTextPrimary);
                tv.setTextSize(13.5f);
                tv.setPadding(dp(10), dp(8), dp(10), dp(8));
                tv.setBackground(rippleRoundedBg(active ? cSubtle : Color.TRANSPARENT, Color.TRANSPARENT, 10));
                tv.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_project");
                        r.put("projectId", pid);
                        callRustAsync(r.toString(), null);
                        drawerLayout.closeDrawer(GravityCompat.START);
                        switchTab(TAB_HOME);
                    } catch (Exception ignored) {}
                });
                drawerProjectsBox.addView(tv);
            }
        }

        TextView cHead = new TextView(this);
        cHead.setText(t("CHATS", "گفتگوها"));
        cHead.setTextColor(cTextMuted);
        cHead.setTextSize(11f);
        cHead.setTypeface(Typeface.DEFAULT_BOLD);
        cHead.setPadding(0, dp(8), 0, dp(4));
        drawerChatsBox.addView(cHead);

        String activeChatId = appState.isNull("active_chat_id") ? "" : appState.optString("active_chat_id", "");
        JSONArray chats = appState.optJSONArray("chats");
        if (chats != null) {
            for (int i = 0; i < chats.length(); i++) {
                JSONObject c = chats.optJSONObject(i);
                if (c == null) continue;
                final String cid = c.optString("id");
                boolean active = cid.equals(activeChatId);
                LinearLayout row = new LinearLayout(this);
                row.setGravity(Gravity.CENTER_VERTICAL);
                row.setPadding(dp(10), dp(6), dp(4), dp(6));
                row.setBackground(rippleRoundedBg(active ? cSubtle : Color.TRANSPARENT, Color.TRANSPARENT, 10));

                TextView tv = new TextView(this);
                tv.setText(c.optString("title", "Chat"));
                tv.setTextColor(active ? cIndigo : cTextSecondary);
                tv.setTextSize(13f);
                tv.setSingleLine(true);
                tv.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_chat");
                        r.put("chatId", cid);
                        callRustAsync(r.toString(), null);
                        drawerLayout.closeDrawer(GravityCompat.START);
                        switchTab(TAB_HOME);
                    } catch (Exception ignored) {}
                });
                row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                FrameLayout del = makeCircleIconButton(R.drawable.ic_trash, 28, 14);
                ((ImageView) del.getChildAt(0)).setColorFilter(cErr, PorterDuff.Mode.SRC_IN);
                del.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "delete_chat");
                        r.put("chatId", cid);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                });
                row.addView(del);
                drawerChatsBox.addView(row);
            }
        }
    }

    private LinearLayout makeCardContainer() {
        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setBackground(roundedBg(cCard, cBorder, 18));
        card.setPadding(dp(16), dp(14), dp(16), dp(14));
        return card;
    }

    private Button makeAccentButton(String text) {
        Button b = new Button(this);
        b.setText(text);
        b.setAllCaps(false);
        b.setTextColor(Color.WHITE);
        b.setTextSize(12.5f);
        b.setTypeface(Typeface.DEFAULT_BOLD);
        b.setBackground(rippleRoundedBg(cIndigo, Color.TRANSPARENT, 12));
        b.setPadding(dp(14), dp(8), dp(14), dp(8));
        b.setMinHeight(0);
        b.setMinimumHeight(0);
        attachPressScale(b);
        return b;
    }

    private Button makeSecondaryButton(String text) {
        Button b = new Button(this);
        b.setText(text);
        b.setAllCaps(false);
        b.setTextColor(cTextPrimary);
        b.setTextSize(12.5f);
        b.setBackground(rippleRoundedBg(cSubtle, cBorder, 12));
        b.setPadding(dp(14), dp(8), dp(14), dp(8));
        b.setMinHeight(0);
        b.setMinimumHeight(0);
        attachPressScale(b);
        return b;
    }

    private TextView makeFieldLabel(String txt) {
        TextView tv = new TextView(this);
        tv.setText(txt);
        tv.setTextColor(cTextSecondary);
        tv.setTextSize(12f);
        tv.setPadding(0, dp(8), 0, dp(4));
        return tv;
    }

    private EditText makeInput(String val, String hint) {
        EditText ed = new EditText(this);
        ed.setText(val);
        ed.setHint(hint);
        ed.setTextColor(cTextPrimary);
        ed.setHintTextColor(cTextMuted);
        ed.setTextSize(13.5f);
        ed.setPadding(dp(11), dp(9), dp(11), dp(9));
        ed.setBackground(roundedBg(cSubtle, cBorder, 12));
        ed.setTextDirection(View.TEXT_DIRECTION_ANY_RTL);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        lp.setMargins(0, dp(2), 0, dp(6));
        ed.setLayoutParams(lp);
        return ed;
    }

    private void cycleHarnessMode() {
        String[] modes = {"agent", "plan", "review", "chat"};
        String cur = appState.optJSONObject("settings") != null
                ? appState.optJSONObject("settings").optString("harness_mode", "agent")
                : "agent";
        int nextIdx = 0;
        for (int i = 0; i < modes.length; i++) {
            if (modes[i].equals(cur)) { nextIdx = (i + 1) % modes.length; break; }
        }
        try {
            JSONObject r = new JSONObject();
            r.put("action", "save_settings");
            r.put("harnessMode", modes[nextIdx]);
            callRustAsync(r.toString(), null);
        } catch (Exception ignored) {}
    }

    private void sendCurrentPrompt() {
        if (isBusy) return;
        String text = composerInput.getText().toString().trim();
        if (text.isEmpty()) return;
        composerInput.setText("");
        isBusy = true;
        sendBtnWrap.setEnabled(false);
        sendBtnWrap.setAlpha(0.55f);
        statusBarText.setText(t("monoai Rust Harness working...", "هارنس مونو در حال پردازش..."));
        busyBanner.setVisibility(View.VISIBLE);
        if (heroRingView != null) heroRingView.setSpinning(true);

        try {
            JSONObject r = new JSONObject();
            r.put("action", "send_message");
            r.put("text", text);
            callRustAsync(r.toString(), resp -> {
                isBusy = false;
                sendBtnWrap.setEnabled(true);
                sendBtnWrap.setAlpha(1f);
                busyBanner.setVisibility(View.GONE);
                if (heroRingView != null) heroRingView.setSpinning(false);
                if (!resp.optBoolean("ok", false)) {
                    toast("Error: " + resp.optString("error", "Unknown error"));
                }
            });
        } catch (Exception e) {
            isBusy = false;
            sendBtnWrap.setEnabled(true);
            sendBtnWrap.setAlpha(1f);
            busyBanner.setVisibility(View.GONE);
            if (heroRingView != null) heroRingView.setSpinning(false);
            toast(e.getMessage());
        }
    }

    private void openFileEditorDialog(String initPath, String initContent) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setBackgroundColor(cCard);
        box.setPadding(dp(14), dp(12), dp(14), dp(12));

        EditText pathEd = makeInput(initPath, "File path (e.g. main.rs)");
        EditText bodyEd = makeInput(initContent, "Code...");
        bodyEd.setSingleLine(false);
        bodyEd.setMinLines(10);
        bodyEd.setTypeface(Typeface.MONOSPACE);
        bodyEd.setTextSize(12.5f);
        bodyEd.setTextDirection(View.TEXT_DIRECTION_LTR);
        box.addView(pathEd);
        box.addView(bodyEd);

        new AlertDialog.Builder(this)
                .setTitle(t("Edit File", "ویرایش فایل"))
                .setView(box)
                .setPositiveButton(t("Save", "ذخیره"), (d, w) -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "write_file");
                        r.put("path", pathEd.getText().toString().trim());
                        r.put("content", bodyEd.getText().toString());
                        callRustAsync(r.toString(), null);
                        toast("Saved " + pathEd.getText().toString().trim());
                    } catch (Exception ignored) {}
                })
                .setNegativeButton(t("Cancel", "انصراف"), null)
                .show();
    }

    private void openDiffDialog() {
        callRustAsync("{\"action\":\"get_diff\"}", resp -> {
            String diff = resp.optString("diff", "No diff available.");
            ScrollView sv = new ScrollView(this);
            sv.setBackgroundColor(cCodeBg);
            TextView tv = new TextView(this);
            tv.setText(diff);
            tv.setTypeface(Typeface.MONOSPACE);
            tv.setTextColor(cCodeText);
            tv.setTextSize(11.5f);
            tv.setTextDirection(View.TEXT_DIRECTION_LTR);
            tv.setPadding(dp(14), dp(12), dp(14), dp(12));
            sv.addView(tv);

            new AlertDialog.Builder(this)
                    .setTitle(t("Workspace Diff", "تغییرات پروژه"))
                    .setView(sv)
                    .setNeutralButton(t("Restore Checkpoint", "بازگشت به چک‌پوینت"), (d, w) ->
                            callRustAsync("{\"action\":\"restore_checkpoint\",\"checkpointId\":\"\"}", r -> toast(t("Checkpoint restored", "چک‌پوینت بازیابی شد"))))
                    .setPositiveButton(t("Close", "بستن"), null)
                    .show();
        });
    }

    private void openProjectDialog(JSONObject existing) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setBackgroundColor(cCard);
        box.setPadding(dp(14), dp(12), dp(14), dp(12));

        EditText nameEd = makeInput(existing != null ? existing.optString("name", "") : "", t("Project name", "نام پروژه"));
        EditText descEd = makeInput(existing != null ? existing.optString("desc", "") : "", t("Description", "توضیح کوتاه"));
        EditText instrEd = makeInput(existing != null ? existing.optString("instructions", "") : "Keep code modular and clean.", t("MONO.md rules", "قوانین MONO.md"));
        instrEd.setSingleLine(false);
        instrEd.setMinLines(3);
        box.addView(nameEd);
        box.addView(descEd);
        box.addView(instrEd);

        new AlertDialog.Builder(this)
                .setTitle(existing != null ? t("Edit Project", "ویرایش پروژه") : t("New Project", "پروژه جدید"))
                .setView(box)
                .setPositiveButton(t("Save", "ذخیره"), (d, w) -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", existing != null ? "update_project" : "create_project");
                        if (existing != null) r.put("projectId", existing.optString("id"));
                        r.put("name", nameEd.getText().toString().trim());
                        r.put("desc", descEd.getText().toString().trim());
                        r.put("instructions", instrEd.getText().toString().trim());
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                })
                .setNegativeButton(t("Cancel", "انصراف"), null)
                .show();
    }

    private void confirmDeleteProject(String pid, String pname) {
        new AlertDialog.Builder(this)
                .setTitle(t("Delete Project", "حذف پروژه"))
                .setMessage(t("Delete \"" + pname + "\" and its chats?", "پروژه «" + pname + "» و چت‌هایش حذف شود؟"))
                .setPositiveButton(t("Delete", "حذف"), (d, w) -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "delete_project");
                        r.put("projectId", pid);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                })
                .setNegativeButton(t("Cancel", "انصراف"), null)
                .show();
    }

    private void openRenameChatDialog(String cid, String curTitle) {
        EditText ed = makeInput(curTitle, t("Chat title", "عنوان گفتگو"));
        new AlertDialog.Builder(this)
                .setTitle(t("Rename Chat", "تغییر نام گفتگو"))
                .setView(ed)
                .setPositiveButton(t("Rename", "تغییر نام"), (d, w) -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "rename_chat");
                        r.put("chatId", cid);
                        r.put("title", ed.getText().toString().trim());
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                })
                .setNegativeButton(t("Cancel", "انصراف"), null)
                .show();
    }

    private JSONObject getActiveScopeJson() {
        String pid = appState.isNull("active_project_id") ? "" : appState.optString("active_project_id", "");
        JSONArray projects = appState.optJSONArray("projects");
        if (!pid.isEmpty() && projects != null) {
            for (int i = 0; i < projects.length(); i++) {
                JSONObject p = projects.optJSONObject(i);
                if (p != null && pid.equals(p.optString("id"))) return p;
            }
        }
        return appState.optJSONObject("scratchpad");
    }

    private String providerLabelFor(String key) {
        for (int i = 0; i < PROVIDER_KEYS.length; i++) {
            if (PROVIDER_KEYS[i].equals(key)) return PROVIDER_LABELS[i];
        }
        return key.toUpperCase();
    }

    private String capitalize(String s) {
        if (s == null || s.isEmpty()) return "Agent";
        return Character.toUpperCase(s.charAt(0)) + s.substring(1);
    }

    private void toast(String msg) {
        Toast.makeText(this, msg, Toast.LENGTH_SHORT).show();
    }

    private void copyToClipboard(String txt) {
        ClipboardManager cm = (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE);
        if (cm != null) {
            cm.setPrimaryClip(ClipData.newPlainText("monoai", txt));
            toast(t("Copied", "کپی شد"));
        }
    }

    // Markdown Prose + Obsidian Code Block Card Renderer
    private void appendRenderedMarkdown(LinearLayout parent, String raw) {
        if (raw == null || raw.isEmpty()) return;
        String[] lines = raw.split("\n", -1);
        boolean inCode = false;
        String codeLang = "code";
        StringBuilder buf = new StringBuilder();

        for (String line : lines) {
            String tr = line.trim();
            if (tr.startsWith("```")) {
                if (!inCode) {
                    appendProseView(parent, buf.toString());
                    buf.setLength(0);
                    inCode = true;
                    codeLang = tr.substring(3).trim();
                    if (codeLang.isEmpty()) codeLang = "code";
                } else {
                    appendCodeBlockCard(parent, codeLang, buf.toString());
                    buf.setLength(0);
                    inCode = false;
                }
                continue;
            }
            if (buf.length() > 0) buf.append('\n');
            buf.append(line);
        }
        if (inCode) {
            appendCodeBlockCard(parent, codeLang, buf.toString());
        } else {
            appendProseView(parent, buf.toString());
        }
    }

    private void appendProseView(LinearLayout parent, String text) {
        String trimmed = text.trim();
        if (trimmed.isEmpty()) return;
        boolean rtl = isPersianText(trimmed);
        TextView body = new TextView(this);
        body.setText(trimmed);
        body.setTextColor(cTextPrimary);
        body.setTextSize(14.3f);
        body.setLineSpacing(dp(3), 1f);
        body.setTextDirection(rtl ? View.TEXT_DIRECTION_RTL : View.TEXT_DIRECTION_LTR);
        body.setGravity(rtl ? Gravity.RIGHT : Gravity.LEFT);
        body.setTextIsSelectable(true);
        body.setPadding(0, dp(5), 0, dp(4));
        parent.addView(body, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));
    }

    private void appendCodeBlockCard(LinearLayout parent, String lang, String code) {
        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setLayoutDirection(View.LAYOUT_DIRECTION_LTR);
        card.setBackground(roundedBg(cCodeBg, Color.parseColor("#252D40"), 14));
        card.setPadding(dp(12), dp(8), dp(12), dp(10));

        LinearLayout head = new LinearLayout(this);
        head.setGravity(Gravity.CENTER_VERTICAL);
        TextView langTv = new TextView(this);
        langTv.setText(lang);
        langTv.setTextColor(Color.parseColor("#9299A6"));
        langTv.setTypeface(Typeface.MONOSPACE);
        langTv.setTextSize(11f);
        head.addView(langTv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        FrameLayout copyBtn = makeCircleIconButton(R.drawable.ic_copy, 26, 14);
        ImageView copyIv = (ImageView) copyBtn.getChildAt(0);
        copyIv.setColorFilter(Color.parseColor("#CFD6E4"), PorterDuff.Mode.SRC_IN);
        copyBtn.setOnClickListener(v -> {
            copyToClipboard(code);
            copyIv.setImageResource(R.drawable.ic_check);
            copyIv.setColorFilter(Color.parseColor("#4ADE80"), PorterDuff.Mode.SRC_IN);
            copyIv.postDelayed(() -> {
                copyIv.setImageResource(R.drawable.ic_copy);
                copyIv.setColorFilter(Color.parseColor("#CFD6E4"), PorterDuff.Mode.SRC_IN);
            }, 1300);
        });
        head.addView(copyBtn);
        card.addView(head);

        TextView codeTv = new TextView(this);
        codeTv.setText(code);
        codeTv.setTextColor(cCodeText);
        codeTv.setTypeface(Typeface.MONOSPACE);
        codeTv.setTextSize(12f);
        codeTv.setTextDirection(View.TEXT_DIRECTION_LTR);
        codeTv.setTextIsSelectable(true);
        codeTv.setPadding(0, dp(6), 0, 0);
        card.addView(codeTv);

        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        lp.setMargins(0, dp(6), 0, dp(6));
        parent.addView(card, lp);
    }

    private class ChatAdapter extends RecyclerView.Adapter<ChatAdapter.Holder> {
        private List<JSONObject> items = new ArrayList<>();
        private int lastAnimatedPos = -1;

        void setMessages(List<JSONObject> list) {
            this.items = list;
            notifyDataSetChanged();
        }

        @NonNull
        @Override
        public Holder onCreateViewHolder(@NonNull ViewGroup parent, int viewType) {
            LinearLayout root = new LinearLayout(parent.getContext());
            root.setOrientation(LinearLayout.VERTICAL);
            root.setLayoutParams(new RecyclerView.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
            ));
            root.setPadding(dp(14), dp(5), dp(14), dp(5));
            return new Holder(root);
        }

        @Override
        public void onBindViewHolder(@NonNull Holder holder, int position) {
            holder.root.removeAllViews();
            JSONObject m = items.get(position);
            String role = m.optString("role", "user");
            String content = m.optString("content", "");

            if ("user".equals(role)) {
                holder.root.setGravity(Gravity.END);
                boolean rtl = isPersianText(content);
                TextView bubble = new TextView(MainActivity.this);
                bubble.setText(content);
                bubble.setTextColor(cUserBubbleText);
                bubble.setTextSize(14.5f);
                bubble.setTextDirection(rtl ? View.TEXT_DIRECTION_RTL : View.TEXT_DIRECTION_LTR);
                bubble.setBackground(roundedBg(cUserBubble, Color.TRANSPARENT, 18));
                bubble.setPadding(dp(15), dp(10), dp(15), dp(10));
                holder.root.addView(bubble, new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
                ));
            } else {
                holder.root.setGravity(Gravity.START);
                LinearLayout card = makeCardContainer();

                LinearLayout head = new LinearLayout(MainActivity.this);
                head.setGravity(Gravity.CENTER_VERTICAL);
                ImageView miniLogo = new ImageView(MainActivity.this);
                miniLogo.setImageResource(R.drawable.ic_mono_logo);
                miniLogo.setColorFilter(cTextPrimary, PorterDuff.Mode.SRC_IN);
                LinearLayout.LayoutParams mlLp = new LinearLayout.LayoutParams(dp(18), dp(18));
                mlLp.setMarginEnd(dp(6));
                head.addView(miniLogo, mlLp);

                TextView brand = new TextView(MainActivity.this);
                brand.setText("monoai  ·  " + capitalize(m.optString("mode", "agent")));
                brand.setTextColor(cTextSecondary);
                brand.setTextSize(12f);
                brand.setTypeface(Typeface.DEFAULT_BOLD);
                head.addView(brand, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                FrameLayout copyBtn = makeCircleIconButton(R.drawable.ic_copy, 28, 15);
                ImageView copyIv = (ImageView) copyBtn.getChildAt(0);
                copyIv.setColorFilter(cIndigo, PorterDuff.Mode.SRC_IN);
                copyBtn.setOnClickListener(v -> {
                    copyToClipboard(content);
                    copyIv.setImageResource(R.drawable.ic_check);
                    copyIv.setColorFilter(cOk, PorterDuff.Mode.SRC_IN);
                    copyIv.postDelayed(() -> {
                        copyIv.setImageResource(R.drawable.ic_copy);
                        copyIv.setColorFilter(cIndigo, PorterDuff.Mode.SRC_IN);
                    }, 1300);
                });
                head.addView(copyBtn);
                card.addView(head);

                String thought = m.optString("thought", "");
                if (!thought.trim().isEmpty()) {
                    boolean thRtl = isPersianText(thought);
                    TextView th = new TextView(MainActivity.this);
                    th.setText(t("Plan / Reasoning:\n", "نقشه و تحلیل:\n") + thought);
                    th.setTextColor(cTextSecondary);
                    th.setTextSize(12f);
                    th.setTextDirection(thRtl ? View.TEXT_DIRECTION_RTL : View.TEXT_DIRECTION_LTR);
                    th.setBackground(roundedBg(cSubtle, cBorder, 12));
                    th.setPadding(dp(10), dp(8), dp(10), dp(8));
                    LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(
                            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                    );
                    tlp.setMargins(0, dp(8), 0, dp(6));
                    card.addView(th, tlp);
                }

                JSONArray tools = m.optJSONArray("tool_runs");
                if (tools != null) {
                    for (int tIdx = 0; tIdx < tools.length(); tIdx++) {
                        JSONObject tr = tools.optJSONObject(tIdx);
                        if (tr == null) continue;
                        String st = tr.optString("status", "ok");
                        int stroke = "ok".equals(st) ? cOk : cErr;
                        TextView tc = new TextView(MainActivity.this);
                        StringBuilder sb = new StringBuilder();
                        sb.append("[").append(tr.optString("name").toUpperCase()).append("] ")
                          .append(tr.optString("target")).append(" — ").append(tr.optString("status_label"));
                        String diff = tr.optString("diff", "");
                        if (!diff.isEmpty()) sb.append("\n").append(diff);
                        tc.setText(sb.toString());
                        tc.setTextColor("ok".equals(st) ? cOk : cErr);
                        tc.setTypeface(Typeface.MONOSPACE);
                        tc.setTextDirection(View.TEXT_DIRECTION_LTR);
                        tc.setTextSize(11f);
                        tc.setBackground(roundedBg(cSubtle, stroke, 10));
                        tc.setPadding(dp(10), dp(7), dp(10), dp(7));
                        LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                        );
                        clp.setMargins(0, dp(4), 0, dp(4));
                        card.addView(tc, clp);
                    }
                }

                appendRenderedMarkdown(card, content);

                String cpId = m.isNull("checkpoint_id") ? "" : m.optString("checkpoint_id", "");
                if (!cpId.isEmpty()) {
                    Button cpBtn = makeSecondaryButton(t("↺ Restore Checkpoint", "↺ بازگشت به چک‌پوینت"));
                    cpBtn.setOnClickListener(v -> {
                        try {
                            JSONObject r = new JSONObject();
                            r.put("action", "restore_checkpoint");
                            r.put("checkpointId", cpId);
                            callRustAsync(r.toString(), res -> toast(t("Checkpoint restored", "چک‌پوینت بازیابی شد")));
                        } catch (Exception ignored) {}
                    });
                    LinearLayout.LayoutParams cplp = new LinearLayout.LayoutParams(
                            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
                    );
                    cplp.setMargins(0, dp(8), 0, 0);
                    card.addView(cpBtn, cplp);
                }

                holder.root.addView(card, new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                ));
            }

            if (position > lastAnimatedPos) {
                lastAnimatedPos = position;
                holder.root.setAlpha(0f);
                holder.root.setTranslationY(dp(12));
                holder.root.animate().alpha(1f).translationY(0f).setDuration(220)
                        .setInterpolator(new DecelerateInterpolator()).start();
            }
        }

        @Override
        public int getItemCount() {
            return items.size();
        }

        class Holder extends RecyclerView.ViewHolder {
            final LinearLayout root;
            Holder(LinearLayout root) {
                super(root);
                this.root = root;
            }
        }
    }
}
