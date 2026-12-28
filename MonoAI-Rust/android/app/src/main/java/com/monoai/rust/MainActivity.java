package com.monoai.rust;

import android.animation.ObjectAnimator;
import android.animation.ValueAnimator;
import android.app.AlertDialog;
import android.os.Handler;
import android.os.Looper;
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
import android.view.animation.AccelerateDecelerateInterpolator;
import android.view.animation.DecelerateInterpolator;
import android.view.animation.OvershootInterpolator;
import android.view.animation.PathInterpolator;
import android.widget.AdapterView;
import android.widget.HorizontalScrollView;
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
import androidx.recyclerview.widget.SimpleItemAnimator;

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
    private static final int TAB_HARNESS = 1;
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

    // Exact monoai.html Burnt Black & Titanium Gray Palette (default darkMode = true)
    private boolean darkMode = true;
    private boolean uiRtl = false;
    private int cCanvas;
    private int cElevated;
    private int cCard;
    private int cStrong;
    private int cSubtle;
    private int cActive;
    private int cBorder;
    private int cBorderStrong;
    private int cTextPrimary;
    private int cTextSecondary;
    private int cTextMuted;
    private int cAccent;
    private int cAccentFg;
    private int cCodeBg;
    private int cCodeHeader;
    private int cCodeText;
    private int cUserBubble;
    private int cUserBubbleText;
    private int cOk;
    private int cErr;
    private int cWarn;

    private final ExecutorService executor = Executors.newSingleThreadExecutor();
    private final Handler uiHandler = new Handler(Looper.getMainLooper());
    private JSONObject appState = new JSONObject();
    private boolean isBusy = false;
    private int activeTab = TAB_HARNESS;
    private long lastBackPressMs = 0L;

    // Optimistic Thinking + Smooth Typewriter Reveal state
    private String pendingUserText = null;
    private String pendingThinkingLabel = "";
    private boolean pendingIsSimple = false;
    private long typingMsgTs = 0L;
    private int typingShownChars = 0;
    private String typingFullText = "";
    private boolean typingIsSimple = false;
    private Runnable typingTickRunnable = null;
    private ObjectAnimator heroFloatAnim = null;
    private ObjectAnimator heroScaleXAnim = null;
    private ObjectAnimator heroScaleYAnim = null;
    private View topBarDivider;
    private View bottomNavDivider;
    private final PathInterpolator silkyEase = new PathInterpolator(0.22f, 1f, 0.36f, 1f);

    // Chrome Views
    private DrawerLayout drawerLayout;
    private LinearLayout mainContainer;
    private LinearLayout topBar;
    private FrameLayout topLeftBtn;
    private ImageView topLeftIcon;
    private TextView topCorePill;
    private FrameLayout topNewChatBtn;
    private ImageView topNewChatIcon;
    private LinearLayout projectTopBar;
    private TextView ptbBackBtn;
    private TextView ptbProjectTitle;
    private TextView ptbNewChatBtn;
    private TextView ptbMonoMdBtn;
    private LinearLayout busyBanner;
    private AuraRingView busySpinner;
    private TextView statusBarText;
    private FrameLayout tabHost;
    private LinearLayout bottomNavBar;
    private final LinearLayout[] navTabItems = new LinearLayout[5];
    private final FrameLayout[] navIconPills = new FrameLayout[5];
    private final ImageView[] navTabIcons = new ImageView[5];
    private final TextView[] navTabLabels = new TextView[5];

    // Drawer Views
    private ScrollView drawerScroll;
    private LinearLayout drawerHeaderRow;
    private ImageView drawerLogoIv;
    private TextView drawerBrand;
    private TextView drawerBadge;
    private LinearLayout drawerNavBox;
    private LinearLayout drawerSimpleChatsBox;
    private LinearLayout drawerProjectsBox;
    private LinearLayout drawerChatsBox;

    // Simple Chat Tab Views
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

    // Harness Tab Views
    private LinearLayout harnessTabView;
    private ScrollView harnessWelcomeScroll;
    private LinearLayout harnessWelcomeContent;
    private RecyclerView harnessChatRecycler;
    private ChatAdapter harnessChatAdapter;
    private LinearLayout composerWrap;
    private LinearLayout composerBox;
    private EditText composerInput;
    private LinearLayout modeSegWrap;
    private final TextView[] modeSegBtns = new TextView[4];
    private TextView autoRunPill;
    private TextView thinkingPill;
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
        applyPaletteValues(true);

        FrameLayout outerRoot = new FrameLayout(this);
        outerRoot.setBackgroundColor(cCanvas);
        outerRoot.addView(buildRootLayout(), new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        MonoSplashOverlay splash = new MonoSplashOverlay(this);
        outerRoot.addView(splash, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        setContentView(outerRoot);
        applyThemeAndDirection();
        registerBackNavigation();
        splash.playAndDismiss();
        initRustCore();
    }

    @Override
    protected void onDestroy() {
        stopTypingAnimation();
        if (heroFloatAnim != null) { heroFloatAnim.cancel(); heroFloatAnim = null; }
        if (heroScaleXAnim != null) { heroScaleXAnim.cancel(); heroScaleXAnim = null; }
        if (heroScaleYAnim != null) { heroScaleYAnim.cancel(); heroScaleYAnim = null; }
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
                    switchTab(TAB_HARNESS);
                    return;
                }
                if (activeTab != TAB_HARNESS) {
                    switchTab(TAB_HARNESS);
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
        if (dark) {
            // Exact monoai.html Burnt Black & Titanium Gray Glassmorphism Palette
            cCanvas = Color.parseColor("#050506");
            cElevated = Color.parseColor("#0B0B0E");
            cCard = Color.parseColor("#141418");
            cStrong = Color.parseColor("#1C1C22");
            cSubtle = Color.parseColor("#19191F");
            cActive = Color.parseColor("#2A2A31");
            cBorder = Color.parseColor("#222228");
            cBorderStrong = Color.parseColor("#36363F");
            cTextPrimary = Color.parseColor("#ECECEF");
            cTextSecondary = Color.parseColor("#A1A1AA");
            cTextMuted = Color.parseColor("#71717A");
            cAccent = Color.parseColor("#E4E4E7");
            cAccentFg = Color.parseColor("#09090B");
            cCodeBg = Color.parseColor("#09090C");
            cCodeHeader = Color.parseColor("#111115");
            cCodeText = Color.parseColor("#E4E4E7");
            cUserBubble = Color.parseColor("#222228");
            cUserBubbleText = Color.parseColor("#ECECEF");
            cOk = Color.parseColor("#4ADE80");
            cErr = Color.parseColor("#F87171");
            cWarn = Color.parseColor("#FBBF24");
        } else {
            // Optional clean Light Monochrome
            cCanvas = Color.parseColor("#F5F5F7");
            cElevated = Color.parseColor("#EFEFF3");
            cCard = Color.parseColor("#FFFFFF");
            cStrong = Color.parseColor("#FFFFFF");
            cSubtle = Color.parseColor("#E9E9EE");
            cActive = Color.parseColor("#DCDBE3");
            cBorder = Color.parseColor("#DCDCE4");
            cBorderStrong = Color.parseColor("#BCBCC8");
            cTextPrimary = Color.parseColor("#121216");
            cTextSecondary = Color.parseColor("#52525B");
            cTextMuted = Color.parseColor("#71717A");
            cAccent = Color.parseColor("#18181B");
            cAccentFg = Color.parseColor("#FAFAFA");
            cCodeBg = Color.parseColor("#0F0F13");
            cCodeHeader = Color.parseColor("#19191E");
            cCodeText = Color.parseColor("#E4E4E7");
            cUserBubble = Color.parseColor("#18181B");
            cUserBubbleText = Color.parseColor("#F4F4F5");
            cOk = Color.parseColor("#16A34A");
            cErr = Color.parseColor("#DC2626");
            cWarn = Color.parseColor("#D97706");
        }

        getWindow().setStatusBarColor(cCanvas);
        getWindow().setNavigationBarColor(cElevated);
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

    private GradientDrawable userBubbleBg() {
        GradientDrawable gd = new GradientDrawable();
        gd.setColor(cUserBubble);
        gd.setStroke(dp(1), cBorderStrong);
        float rBig = dp(22);
        float rTail = dp(6);
        if (uiRtl) {
            gd.setCornerRadii(new float[]{rBig, rBig, rBig, rBig, rBig, rBig, rTail, rTail});
        } else {
            gd.setCornerRadii(new float[]{rBig, rBig, rBig, rBig, rTail, rTail, rBig, rBig});
        }
        return gd;
    }

    private Drawable rippleRoundedBg(int fill, int stroke, int radiusDp) {
        GradientDrawable content = roundedBg(fill, stroke, radiusDp);
        int rippleColor = darkMode ? Color.argb(38, 255, 255, 255) : Color.argb(26, 0, 0, 0);
        return new RippleDrawable(ColorStateList.valueOf(rippleColor), content, content);
    }

    private void attachPressScale(View v) {
        v.setOnTouchListener((view, event) -> {
            int act = event.getAction();
            if (act == MotionEvent.ACTION_DOWN) {
                view.animate().cancel();
                view.animate().scaleX(0.94f).scaleY(0.94f).alpha(0.88f)
                        .setDuration(75).setInterpolator(silkyEase).start();
            } else if (act == MotionEvent.ACTION_UP || act == MotionEvent.ACTION_CANCEL) {
                view.animate().cancel();
                view.animate().scaleX(1f).scaleY(1f).alpha(1f)
                        .setDuration(185).setInterpolator(silkyEase).start();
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

        // 1. TOP BAR (clean monochrome: 38dp left button | centered Mono Core pill | 38dp + button)
        topBar = new LinearLayout(this);
        topBar.setOrientation(LinearLayout.HORIZONTAL);
        topBar.setGravity(Gravity.CENTER_VERTICAL);
        topBar.setPadding(dp(12), dp(8), dp(12), dp(8));

        topLeftBtn = makeCircleIconButton(R.drawable.ic_menu, 38, 19);
        topLeftIcon = (ImageView) topLeftBtn.getChildAt(0);
        topLeftBtn.setOnClickListener(v -> handleTopLeftClick());
        topBar.addView(topLeftBtn);

        LinearLayout centerSlot = new LinearLayout(this);
        centerSlot.setGravity(Gravity.CENTER);
        topCorePill = new TextView(this);
        topCorePill.setText("Mono Core  ·  API Key");
        topCorePill.setTextSize(12.3f);
        topCorePill.setTypeface(Typeface.DEFAULT_BOLD);
        topCorePill.setSingleLine(true);
        topCorePill.setGravity(Gravity.CENTER);
        topCorePill.setMinHeight(dp(34));
        topCorePill.setPadding(dp(16), dp(6), dp(16), dp(6));
        topCorePill.setOnClickListener(v -> switchTab(TAB_SETTINGS));
        attachPressScale(topCorePill);
        centerSlot.addView(topCorePill);
        topBar.addView(centerSlot, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        topNewChatBtn = makeCircleIconButton(R.drawable.ic_plus, 38, 19);
        topNewChatIcon = (ImageView) topNewChatBtn.getChildAt(0);
        topNewChatBtn.setOnClickListener(v -> {
            if (activeTab == TAB_CHAT) {
                callRustAsync("{\"action\":\"new_simple_chat\"}", null);
            } else {
                callRustAsync("{\"action\":\"new_chat\",\"exitProject\":false}", null);
                switchTab(TAB_HARNESS);
            }
        });
        topBar.addView(topNewChatBtn);

        mainContainer.addView(topBar, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        topBarDivider = new View(this);
        mainContainer.addView(topBarDivider, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(1)
        ));

        // 2. Claude-Style Project Top Bar (shown inside a Project on Harness tab)
        projectTopBar = new LinearLayout(this);
        projectTopBar.setOrientation(LinearLayout.HORIZONTAL);
        projectTopBar.setGravity(Gravity.CENTER_VERTICAL);
        projectTopBar.setVisibility(View.GONE);
        projectTopBar.setPadding(dp(12), dp(6), dp(12), dp(6));

        ptbBackBtn = new TextView(this);
        ptbBackBtn.setTextSize(11.5f);
        ptbBackBtn.setPadding(dp(9), dp(4), dp(9), dp(4));
        ptbBackBtn.setOnClickListener(v -> {
            callRustAsync("{\"action\":\"select_project\",\"projectId\":\"\"}", null);
            switchTab(TAB_PROJECTS);
        });
        projectTopBar.addView(ptbBackBtn);

        ptbProjectTitle = new TextView(this);
        ptbProjectTitle.setTextSize(12.5f);
        ptbProjectTitle.setTypeface(Typeface.DEFAULT_BOLD);
        ptbProjectTitle.setSingleLine(true);
        ptbProjectTitle.setPadding(dp(8), 0, dp(8), 0);
        projectTopBar.addView(ptbProjectTitle, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        ptbNewChatBtn = new TextView(this);
        ptbNewChatBtn.setTextSize(11.5f);
        ptbNewChatBtn.setPadding(dp(8), dp(4), dp(8), dp(4));
        ptbNewChatBtn.setOnClickListener(v -> callRustAsync("{\"action\":\"new_chat\",\"exitProject\":false}", null));
        projectTopBar.addView(ptbNewChatBtn);

        ptbMonoMdBtn = new TextView(this);
        ptbMonoMdBtn.setTextSize(11.5f);
        ptbMonoMdBtn.setPadding(dp(8), dp(4), dp(8), dp(4));
        ptbMonoMdBtn.setOnClickListener(v -> switchTab(TAB_FILES));
        LinearLayout.LayoutParams mmLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        mmLp.setMarginStart(dp(6));
        projectTopBar.addView(ptbMonoMdBtn, mmLp);

        mainContainer.addView(projectTopBar, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        // Busy Banner
        busyBanner = new LinearLayout(this);
        busyBanner.setVisibility(View.GONE);
        busyBanner.setGravity(Gravity.CENTER_VERTICAL);
        busyBanner.setPadding(dp(14), dp(6), dp(14), dp(6));
        busySpinner = new AuraRingView(this);
        busyBanner.addView(busySpinner);
        statusBarText = new TextView(this);
        statusBarText.setTextSize(12f);
        statusBarText.setPadding(dp(8), 0, 0, 0);
        busyBanner.addView(statusBarText);
        mainContainer.addView(busyBanner);

        // 3. TAB HOST
        tabHost = new FrameLayout(this);
        mainContainer.addView(tabHost, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        ));

        // TAB 0: SIMPLE CHAT
        simpleChatTabView = new LinearLayout(this);
        simpleChatTabView.setOrientation(LinearLayout.VERTICAL);
        simpleChatTabView.setVisibility(View.GONE);

        simpleWelcomeScroll = new ScrollView(this);
        simpleWelcomeScroll.setFillViewport(true);
        simpleWelcomeContent = new LinearLayout(this);
        simpleWelcomeContent.setOrientation(LinearLayout.VERTICAL);
        simpleWelcomeContent.setGravity(Gravity.CENTER);
        simpleWelcomeContent.setPadding(dp(16), dp(14), dp(16), dp(18));
        simpleWelcomeScroll.addView(simpleWelcomeContent);
        simpleChatTabView.addView(simpleWelcomeScroll, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        ));

        simpleChatRecycler = new RecyclerView(this);
        simpleChatRecycler.setVisibility(View.GONE);
        LinearLayoutManager slm = new LinearLayoutManager(this);
        slm.setStackFromEnd(true);
        simpleChatRecycler.setLayoutManager(slm);
        if (simpleChatRecycler.getItemAnimator() instanceof SimpleItemAnimator) {
            ((SimpleItemAnimator) simpleChatRecycler.getItemAnimator()).setSupportsChangeAnimations(false);
        }
        simpleChatAdapter = new ChatAdapter();
        simpleChatRecycler.setAdapter(simpleChatAdapter);
        simpleChatTabView.addView(simpleChatRecycler, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        ));

        simpleComposerWrap = new LinearLayout(this);
        simpleComposerWrap.setOrientation(LinearLayout.VERTICAL);
        simpleComposerWrap.setPadding(dp(12), dp(6), dp(12), dp(10));

        simpleComposerBox = new LinearLayout(this);
        simpleComposerBox.setOrientation(LinearLayout.VERTICAL);
        simpleComposerBox.setPadding(dp(14), dp(10), dp(10), dp(9));

        simpleComposerInput = new EditText(this);
        simpleComposerInput.setTextSize(14.6f);
        simpleComposerInput.setBackground(null);
        simpleComposerInput.setMaxLines(4);
        simpleComposerInput.setMinHeight(dp(36));
        simpleComposerInput.setTextDirection(View.TEXT_DIRECTION_ANY_RTL);
        simpleComposerInput.setOnFocusChangeListener((v, hasFocus) ->
                simpleComposerBox.setBackground(roundedBg(cStrong, hasFocus ? cTextSecondary : cBorderStrong, 20))
        );
        simpleComposerBox.addView(simpleComposerInput, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        LinearLayout sCompRow = new LinearLayout(this);
        sCompRow.setOrientation(LinearLayout.HORIZONTAL);
        sCompRow.setGravity(Gravity.CENTER_VERTICAL);
        sCompRow.setPadding(0, dp(8), 0, 0);

        simplePersonaChip = new TextView(this);
        simplePersonaChip.setText("General ▾");
        simplePersonaChip.setTextSize(11.8f);
        simplePersonaChip.setGravity(Gravity.CENTER);
        simplePersonaChip.setMinHeight(dp(32));
        simplePersonaChip.setPadding(dp(12), dp(5), dp(12), dp(5));
        simplePersonaChip.setOnClickListener(v -> cycleSimplePersona());
        attachPressScale(simplePersonaChip);
        sCompRow.addView(simplePersonaChip);
        sCompRow.addView(new View(this), new LinearLayout.LayoutParams(0, 1, 1f));

        simpleSendBtnWrap = makeCircleIconButton(R.drawable.ic_send, 38, 18);
        simpleSendBtnIcon = (ImageView) simpleSendBtnWrap.getChildAt(0);
        simpleSendBtnWrap.setAlpha(0.45f);
        simpleSendBtnWrap.setOnClickListener(v -> sendSimplePrompt());
        sCompRow.addView(simpleSendBtnWrap);

        simpleComposerInput.addTextChangedListener(new TextWatcher() {
            @Override public void beforeTextChanged(CharSequence s, int a, int b, int c) {}
            @Override public void onTextChanged(CharSequence s, int a, int b, int c) {}
            @Override public void afterTextChanged(Editable e) {
                boolean ready = !isBusy && e.toString().trim().length() > 0;
                simpleSendBtnWrap.animate().alpha(ready ? 1f : 0.45f)
                        .scaleX(ready ? 1f : 0.94f).scaleY(ready ? 1f : 0.94f)
                        .setDuration(160).setInterpolator(silkyEase).start();
            }
        });

        simpleComposerBox.addView(sCompRow);
        simpleComposerWrap.addView(simpleComposerBox);
        simpleChatTabView.addView(simpleComposerWrap);

        tabHost.addView(simpleChatTabView, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        // TAB 1: HARNESS CHAT (default view matching monoai.html!)
        harnessTabView = new LinearLayout(this);
        harnessTabView.setOrientation(LinearLayout.VERTICAL);

        harnessWelcomeScroll = new ScrollView(this);
        harnessWelcomeScroll.setFillViewport(true);
        harnessWelcomeContent = new LinearLayout(this);
        harnessWelcomeContent.setOrientation(LinearLayout.VERTICAL);
        harnessWelcomeContent.setGravity(Gravity.CENTER);
        harnessWelcomeContent.setPadding(dp(16), dp(14), dp(16), dp(18));
        harnessWelcomeScroll.addView(harnessWelcomeContent);
        harnessTabView.addView(harnessWelcomeScroll, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        ));

        harnessChatRecycler = new RecyclerView(this);
        harnessChatRecycler.setVisibility(View.GONE);
        LinearLayoutManager hlm = new LinearLayoutManager(this);
        hlm.setStackFromEnd(true);
        harnessChatRecycler.setLayoutManager(hlm);
        if (harnessChatRecycler.getItemAnimator() instanceof SimpleItemAnimator) {
            ((SimpleItemAnimator) harnessChatRecycler.getItemAnimator()).setSupportsChangeAnimations(false);
        }
        harnessChatAdapter = new ChatAdapter();
        harnessChatRecycler.setAdapter(harnessChatAdapter);
        harnessTabView.addView(harnessChatRecycler, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        ));

        // Floating Glass Composer matching monoai.html (.composer-box)
        composerWrap = new LinearLayout(this);
        composerWrap.setOrientation(LinearLayout.VERTICAL);
        composerWrap.setPadding(dp(12), dp(6), dp(12), dp(10));

        composerBox = new LinearLayout(this);
        composerBox.setOrientation(LinearLayout.VERTICAL);
        composerBox.setPadding(dp(13), dp(10), dp(10), dp(8));

        composerInput = new EditText(this);
        composerInput.setTextSize(14.6f);
        composerInput.setBackground(null);
        composerInput.setMaxLines(4);
        composerInput.setMinHeight(dp(36));
        composerInput.setTextDirection(View.TEXT_DIRECTION_ANY_RTL);
        composerInput.setOnFocusChangeListener((v, hasFocus) ->
                composerBox.setBackground(roundedBg(cStrong, hasFocus ? cTextSecondary : cBorderStrong, 20))
        );
        composerBox.addView(composerInput, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        LinearLayout composerRow = new LinearLayout(this);
        composerRow.setOrientation(LinearLayout.HORIZONTAL);
        composerRow.setGravity(Gravity.CENTER_VERTICAL);
        composerRow.setPadding(0, dp(8), 0, 0);

        // Horizontally scrollable controls tray — zero crowding or clipping on any phone width!
        HorizontalScrollView controlsTray = new HorizontalScrollView(this);
        controlsTray.setHorizontalScrollBarEnabled(false);
        controlsTray.setOverScrollMode(View.OVER_SCROLL_NEVER);
        LinearLayout controlsInner = new LinearLayout(this);
        controlsInner.setOrientation(LinearLayout.HORIZONTAL);
        controlsInner.setGravity(Gravity.CENTER_VERTICAL);
        controlsTray.addView(controlsInner);

        // Clean Segmented Switch: Agent | Plan | Review | Chat
        modeSegWrap = new LinearLayout(this);
        modeSegWrap.setOrientation(LinearLayout.HORIZONTAL);
        modeSegWrap.setGravity(Gravity.CENTER_VERTICAL);
        modeSegWrap.setPadding(dp(3), dp(3), dp(3), dp(3));
        final String[] modeKeys = {"agent", "plan", "review", "chat"};
        final String[] modeNames = {"Agent", "Plan", "Review", "Chat"};
        for (int i = 0; i < 4; i++) {
            final String mk = modeKeys[i];
            TextView mb = new TextView(this);
            mb.setText(modeNames[i]);
            mb.setTextSize(11.4f);
            mb.setGravity(Gravity.CENTER);
            mb.setMinHeight(dp(26));
            mb.setPadding(dp(10), dp(4), dp(10), dp(4));
            attachPressScale(mb);
            mb.setOnClickListener(v -> {
                try {
                    JSONObject r = new JSONObject();
                    r.put("action", "save_settings");
                    r.put("harnessMode", mk);
                    callRustAsync(r.toString(), null);
                } catch (Exception ignored) {}
            });
            modeSegBtns[i] = mb;
            modeSegWrap.addView(mb);
        }
        controlsInner.addView(modeSegWrap);

        autoRunPill = new TextView(this);
        autoRunPill.setText("● Auto");
        autoRunPill.setTextSize(11.3f);
        autoRunPill.setGravity(Gravity.CENTER);
        autoRunPill.setMinHeight(dp(32));
        autoRunPill.setPadding(dp(11), dp(4), dp(11), dp(4));
        attachPressScale(autoRunPill);
        autoRunPill.setOnClickListener(v -> {
            JSONObject s = appState.optJSONObject("settings");
            boolean cur = s == null || s.optBoolean("auto_run", true);
            saveBoolSetting("autoRun", !cur);
        });
        LinearLayout.LayoutParams arLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        arLp.setMarginStart(dp(6));
        controlsInner.addView(autoRunPill, arLp);

        thinkingPill = new TextView(this);
        thinkingPill.setText("● Think");
        thinkingPill.setTextSize(11.3f);
        thinkingPill.setGravity(Gravity.CENTER);
        thinkingPill.setMinHeight(dp(32));
        thinkingPill.setPadding(dp(11), dp(4), dp(11), dp(4));
        attachPressScale(thinkingPill);
        thinkingPill.setOnClickListener(v -> {
            JSONObject s = appState.optJSONObject("settings");
            boolean cur = s == null || s.optBoolean("thinking", true);
            saveBoolSetting("thinking", !cur);
        });
        LinearLayout.LayoutParams thpLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        thpLp.setMarginStart(dp(6));
        controlsInner.addView(thinkingPill, thpLp);

        composerRow.addView(controlsTray, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        sendBtnWrap = makeCircleIconButton(R.drawable.ic_send, 38, 18);
        sendBtnIcon = (ImageView) sendBtnWrap.getChildAt(0);
        sendBtnWrap.setAlpha(0.45f);
        sendBtnWrap.setOnClickListener(v -> sendCurrentPrompt());
        LinearLayout.LayoutParams sbLp = (LinearLayout.LayoutParams) sendBtnWrap.getLayoutParams();
        sbLp.setMarginStart(dp(8));
        composerRow.addView(sendBtnWrap, sbLp);

        composerInput.addTextChangedListener(new TextWatcher() {
            @Override public void beforeTextChanged(CharSequence s, int a, int b, int c) {}
            @Override public void onTextChanged(CharSequence s, int a, int b, int c) {}
            @Override public void afterTextChanged(Editable e) {
                boolean ready = !isBusy && e.toString().trim().length() > 0;
                sendBtnWrap.animate().alpha(ready ? 1f : 0.45f)
                        .scaleX(ready ? 1f : 0.94f).scaleY(ready ? 1f : 0.94f)
                        .setDuration(160).setInterpolator(silkyEase).start();
            }
        });

        composerBox.addView(composerRow);
        composerWrap.addView(composerBox);
        harnessTabView.addView(composerWrap);

        tabHost.addView(harnessTabView, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        // TAB 2: PROJECTS
        projectsTabScroll = new ScrollView(this);
        projectsTabScroll.setVisibility(View.GONE);
        projectsTabContent = new LinearLayout(this);
        projectsTabContent.setOrientation(LinearLayout.VERTICAL);
        projectsTabContent.setPadding(dp(16), dp(10), dp(16), dp(22));
        projectsTabScroll.addView(projectsTabContent);
        tabHost.addView(projectsTabScroll, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        // TAB 3: FILES & MONO.MD
        filesTabScroll = new ScrollView(this);
        filesTabScroll.setVisibility(View.GONE);
        filesTabContent = new LinearLayout(this);
        filesTabContent.setOrientation(LinearLayout.VERTICAL);
        filesTabContent.setPadding(dp(16), dp(10), dp(16), dp(22));
        filesTabScroll.addView(filesTabContent);
        tabHost.addView(filesTabScroll, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        // TAB 4: SETTINGS
        settingsTabScroll = new ScrollView(this);
        settingsTabScroll.setVisibility(View.GONE);
        settingsTabContent = new LinearLayout(this);
        settingsTabContent.setOrientation(LinearLayout.VERTICAL);
        settingsTabContent.setPadding(dp(16), dp(10), dp(16), dp(24));
        settingsTabScroll.addView(settingsTabContent);
        tabHost.addView(settingsTabScroll, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        bottomNavDivider = new View(this);
        mainContainer.addView(bottomNavDivider, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(1)
        ));

        // 4. SLEEK MONOCHROME 5-TAB BOTTOM NAV BAR
        bottomNavBar = new LinearLayout(this);
        bottomNavBar.setOrientation(LinearLayout.HORIZONTAL);
        bottomNavBar.setGravity(Gravity.CENTER_VERTICAL);
        bottomNavBar.setMinimumHeight(dp(58));
        bottomNavBar.setPadding(dp(6), dp(6), dp(6), dp(8));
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
            item.setPadding(dp(2), dp(2), dp(2), dp(2));
            item.setOnClickListener(v -> switchTab(tabIdx));
            attachPressScale(item);

            FrameLayout iconPill = new FrameLayout(this);
            ImageView iv = new ImageView(this);
            iv.setImageResource(tabIcons[i]);
            FrameLayout.LayoutParams ilp = new FrameLayout.LayoutParams(dp(19), dp(19));
            ilp.gravity = Gravity.CENTER;
            iconPill.addView(iv, ilp);
            item.addView(iconPill, new LinearLayout.LayoutParams(dp(44), dp(26)));

            TextView lbl = new TextView(this);
            lbl.setTextSize(10.4f);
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

        // 5. LEFT DRAWER (matching monoai.html sidebar: Logo + HARNESS | Library | Simple Chats | Projects | Chats)
        drawerScroll = new ScrollView(this);
        DrawerLayout.LayoutParams dlp = new DrawerLayout.LayoutParams(dp(286), ViewGroup.LayoutParams.MATCH_PARENT);
        dlp.gravity = GravityCompat.START;
        drawerLayout.addView(drawerScroll, dlp);

        LinearLayout drawerContent = new LinearLayout(this);
        drawerContent.setOrientation(LinearLayout.VERTICAL);
        drawerContent.setPadding(dp(14), dp(16), dp(14), dp(22));
        drawerScroll.addView(drawerContent);

        drawerHeaderRow = new LinearLayout(this);
        drawerHeaderRow.setGravity(Gravity.CENTER_VERTICAL);
        drawerLogoIv = new ImageView(this);
        drawerLogoIv.setImageResource(R.drawable.ic_mono_logo);
        LinearLayout.LayoutParams dlLp = new LinearLayout.LayoutParams(dp(20), dp(20));
        dlLp.setMarginEnd(dp(8));
        drawerHeaderRow.addView(drawerLogoIv, dlLp);

        drawerBrand = new TextView(this);
        drawerBrand.setText("MonoAI");
        drawerBrand.setTextSize(19.5f);
        drawerBrand.setTypeface(Typeface.SERIF, Typeface.BOLD);
        drawerHeaderRow.addView(drawerBrand);

        drawerBadge = new TextView(this);
        drawerBadge.setText("HARNESS");
        drawerBadge.setTextSize(9.5f);
        drawerBadge.setPadding(dp(6), dp(2), dp(6), dp(2));
        LinearLayout.LayoutParams bLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        bLp.setMarginStart(dp(8));
        drawerHeaderRow.addView(drawerBadge, bLp);
        drawerContent.addView(drawerHeaderRow);

        drawerNavBox = new LinearLayout(this);
        drawerNavBox.setOrientation(LinearLayout.VERTICAL);
        drawerNavBox.setPadding(0, dp(14), 0, dp(8));
        drawerContent.addView(drawerNavBox);

        drawerProjectsBox = new LinearLayout(this);
        drawerProjectsBox.setOrientation(LinearLayout.VERTICAL);
        drawerProjectsBox.setPadding(0, dp(8), 0, dp(8));
        drawerContent.addView(drawerProjectsBox);

        drawerChatsBox = new LinearLayout(this);
        drawerChatsBox.setOrientation(LinearLayout.VERTICAL);
        drawerChatsBox.setPadding(0, dp(8), 0, dp(8));
        drawerContent.addView(drawerChatsBox);

        drawerSimpleChatsBox = new LinearLayout(this);
        drawerSimpleChatsBox.setOrientation(LinearLayout.VERTICAL);
        drawerSimpleChatsBox.setPadding(0, dp(8), 0, dp(8));
        drawerContent.addView(drawerSimpleChatsBox);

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
        if (activeTab != TAB_HARNESS) {
            switchTab(TAB_HARNESS);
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
        topBar.setBackgroundColor(darkMode ? Color.parseColor("#08080A") : cCanvas);

        boolean hasActiveSimple = !(appState.isNull("active_simple_chat_id") || appState.optString("active_simple_chat_id", "").isEmpty());
        boolean hasActiveHarness = !(appState.isNull("active_chat_id") || appState.optString("active_chat_id", "").isEmpty());
        boolean showBack = (activeTab == TAB_CHAT && hasActiveSimple)
                || (activeTab == TAB_HARNESS && hasActiveHarness)
                || (activeTab != TAB_HARNESS && activeTab != TAB_CHAT);

        topLeftIcon.setImageResource(showBack ? R.drawable.ic_back : R.drawable.ic_menu);
        topLeftIcon.setRotation(showBack && uiRtl ? 180f : 0f);
        topLeftIcon.setColorFilter(cTextSecondary, PorterDuff.Mode.SRC_IN);
        topLeftBtn.setBackground(rippleRoundedBg(Color.TRANSPARENT, Color.TRANSPARENT, 10));

        topCorePill.setTextColor(cTextSecondary);
        topCorePill.setBackground(rippleRoundedBg(cCard, cBorder, 18));

        topNewChatIcon.setColorFilter(cTextPrimary, PorterDuff.Mode.SRC_IN);
        topNewChatBtn.setBackground(rippleRoundedBg(cCard, cBorder, 10));

        projectTopBar.setBackground(roundedBg(darkMode ? Color.parseColor("#0E0E12") : cElevated, cBorder, 0));
        ptbBackBtn.setTextColor(cTextSecondary);
        ptbBackBtn.setBackground(rippleRoundedBg(cSubtle, cBorder, 8));
        ptbBackBtn.setText(t("← Projects", "← پروژه‌ها"));
        ptbProjectTitle.setTextColor(cTextPrimary);
        ptbNewChatBtn.setTextColor(cTextSecondary);
        ptbNewChatBtn.setBackground(rippleRoundedBg(cSubtle, cBorder, 8));
        ptbNewChatBtn.setText(t("+ Chat", "+ چت"));
        ptbMonoMdBtn.setTextColor(cTextSecondary);
        ptbMonoMdBtn.setBackground(rippleRoundedBg(cSubtle, cBorder, 8));

        busyBanner.setBackgroundColor(cElevated);
        busySpinner.setColors(cBorderStrong, cAccent);
        statusBarText.setTextColor(cTextSecondary);

        // Simple Chat composer
        simpleChatRecycler.setBackgroundColor(cCanvas);
        simpleComposerWrap.setBackgroundColor(cCanvas);
        simpleComposerBox.setBackground(roundedBg(cStrong, cBorderStrong, 20));
        simpleComposerInput.setTextColor(cTextPrimary);
        simpleComposerInput.setHintTextColor(cTextMuted);
        simpleComposerInput.setHint(t("Message MonoAI...", "پیام خود را بنویسید..."));
        simplePersonaChip.setTextColor(cTextPrimary);
        simplePersonaChip.setBackground(rippleRoundedBg(cSubtle, cBorder, 9));
        simpleSendBtnWrap.setBackground(rippleRoundedBg(cAccent, Color.TRANSPARENT, 10));
        simpleSendBtnIcon.setColorFilter(cAccentFg, PorterDuff.Mode.SRC_IN);

        // Harness composer (exact monoai.html .composer-box style!)
        harnessChatRecycler.setBackgroundColor(cCanvas);
        composerWrap.setBackgroundColor(cCanvas);
        composerBox.setBackground(roundedBg(cStrong, cBorderStrong, 20));
        composerInput.setTextColor(cTextPrimary);
        composerInput.setHintTextColor(cTextMuted);
        composerInput.setHint(t(
                "How can I help you today?",
                "امروز چطور می‌تونم کمکت کنم؟"
        ));
        modeSegWrap.setBackground(roundedBg(cElevated, cBorder, 9));
        sendBtnWrap.setBackground(rippleRoundedBg(cAccent, Color.TRANSPARENT, 10));
        sendBtnIcon.setColorFilter(cAccentFg, PorterDuff.Mode.SRC_IN);

        JSONObject s = appState.optJSONObject("settings");
        String curMode = s != null ? s.optString("harness_mode", "agent") : "agent";
        String[] modeKeys = {"agent", "plan", "review", "chat"};
        topBarDivider.setBackgroundColor(cBorder);
        bottomNavDivider.setBackgroundColor(cBorder);

        for (int i = 0; i < 4; i++) {
            boolean act = modeKeys[i].equals(curMode);
            modeSegBtns[i].setTextColor(act ? cTextPrimary : cTextMuted);
            modeSegBtns[i].setTypeface(Typeface.DEFAULT, act ? Typeface.BOLD : Typeface.NORMAL);
            modeSegBtns[i].setBackground(act ? roundedBg(cActive, cBorderStrong, 8) : null);
        }
        boolean autoRunOn = s == null || s.optBoolean("auto_run", true);
        boolean thinkOn = s == null || s.optBoolean("thinking", true);
        autoRunPill.setText((autoRunOn ? "● " : "○ ") + t("Auto", "خودکار"));
        autoRunPill.setTextColor(autoRunOn ? cTextPrimary : cTextMuted);
        autoRunPill.setBackground(rippleRoundedBg(autoRunOn ? cActive : cSubtle, autoRunOn ? cBorderStrong : cBorder, 10));
        thinkingPill.setText((thinkOn ? "● " : "○ ") + t("Think", "تفکر"));
        thinkingPill.setTextColor(thinkOn ? cTextPrimary : cTextMuted);
        thinkingPill.setBackground(rippleRoundedBg(thinkOn ? cActive : cSubtle, thinkOn ? cBorderStrong : cBorder, 10));

        // Bottom Nav Bar (monochrome burnt black!)
        bottomNavBar.setBackgroundColor(cElevated);
        drawerScroll.setBackgroundColor(cElevated);
        drawerBrand.setTextColor(cTextPrimary);
        drawerBadge.setTextColor(cTextSecondary);
        drawerBadge.setBackground(roundedBg(cSubtle, cBorder, 6));
        drawerLogoIv.clearColorFilter();
        if (!darkMode) {
            drawerLogoIv.setColorFilter(cTextPrimary, PorterDuff.Mode.SRC_IN);
        }

        String[] labels = {
                t("Chat", "چت ساده"),
                t("Harness", "هارنس"),
                t("Projects", "پروژه‌ها"),
                t("Files", "فایل‌ها"),
                t("Settings", "تنظیمات")
        };
        for (int i = 0; i < 5; i++) {
            boolean active = (i == activeTab);
            navTabLabels[i].setText(labels[i]);
            navTabLabels[i].setTextColor(active ? cTextPrimary : cTextMuted);
            navTabLabels[i].setTypeface(Typeface.DEFAULT, active ? Typeface.BOLD : Typeface.NORMAL);
            navTabIcons[i].setColorFilter(active ? cTextPrimary : cTextMuted, PorterDuff.Mode.SRC_IN);
            navIconPills[i].setBackground(active ? roundedBg(cActive, cBorder, 12) : null);
        }
    }

    private void switchTab(int tabIdx) {
        if (activeTab == tabIdx) {
            applyThemeAndDirection();
            updateProjectTopBar();
            return;
        }
        activeTab = tabIdx;
        View[] views = {simpleChatTabView, harnessTabView, projectsTabScroll, filesTabScroll, settingsTabScroll};
        for (int i = 0; i < 5; i++) {
            if (i == tabIdx) {
                views[i].animate().cancel();
                views[i].setVisibility(View.VISIBLE);
                views[i].setAlpha(0f);
                views[i].setTranslationY(dp(12));
                views[i].animate().alpha(1f).translationY(0f).setDuration(235)
                        .setInterpolator(silkyEase).start();
            } else {
                views[i].animate().cancel();
                views[i].setVisibility(View.GONE);
            }
        }
        applyThemeAndDirection();
        FrameLayout pill = navIconPills[tabIdx];
        pill.animate().cancel();
        pill.setScaleX(0.84f);
        pill.setScaleY(0.84f);
        pill.animate().scaleX(1f).scaleY(1f).setDuration(240)
                .setInterpolator(new OvershootInterpolator(1.35f)).start();
        updateProjectTopBar();
        if (tabIdx == TAB_CHAT) renderSimpleChatTab();
        else if (tabIdx == TAB_HARNESS) renderHarnessTab();
        else if (tabIdx == TAB_PROJECTS) renderProjectsTab();
        else if (tabIdx == TAB_FILES) renderFilesTab();
        else if (tabIdx == TAB_SETTINGS) renderSettingsTab();
    }

    private void updateProjectTopBar() {
        String activeProjId = appState.isNull("active_project_id") ? "" : appState.optString("active_project_id", "");
        if (activeTab != TAB_HARNESS || activeProjId.isEmpty()) {
            projectTopBar.setVisibility(View.GONE);
            return;
        }
        JSONObject p = getActiveScopeJson();
        String pname = p != null ? p.optString("name", "Project") : "Project";
        JSONObject files = p != null ? p.optJSONObject("files") : null;
        int fcnt = files != null ? files.length() : 0;
        ptbProjectTitle.setText(pname);
        ptbMonoMdBtn.setText("MONO.md (" + fcnt + ")");
        projectTopBar.setVisibility(View.VISIBLE);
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
        callRustAsync(reqJson, cb, false);
    }

    private void callRustAsync(String reqJson, RpcCallback cb, boolean skipSettingsRerender) {
        executor.execute(() -> {
            try {
                String raw = RustBridge.dispatch(reqJson);
                JSONObject resp = new JSONObject(raw != null ? raw : "{\"ok\":false,\"error\":\"Empty Rust response\"}");
                runOnUiThread(() -> {
                    if (resp.has("state")) {
                        JSONObject st = resp.optJSONObject("state");
                        if (st != null) {
                            appState = st;
                            JSONObject s = appState.optJSONObject("settings");
                            if (s != null) {
                                boolean savedDark = s.optBoolean("dark_mode", true);
                                boolean savedRtl = s.optBoolean("ui_rtl", false);
                                if (savedDark != darkMode) applyPaletteValues(savedDark);
                                uiRtl = savedRtl;
                            }
                            applyThemeAndDirection();
                            updateProjectTopBar();
                            refreshAllUI(skipSettingsRerender);
                        }
                    }
                    if (cb != null) cb.onDone(resp);
                });
            } catch (Throwable e) {
                runOnUiThread(() -> {
                    String errMsg = e.getMessage() != null ? e.getMessage() : e.toString();
                    toast("Rust Core Error: " + errMsg);
                    if (cb != null) {
                        try {
                            JSONObject errResp = new JSONObject();
                            errResp.put("ok", false);
                            errResp.put("error", errMsg);
                            cb.onDone(errResp);
                        } catch (Exception ignored) {}
                    }
                });
            }
        });
    }

    private void refreshAllUI() {
        refreshAllUI(false);
    }

    private void refreshAllUI(boolean skipSettingsRerender) {
        if (appState == null) return;
        JSONObject settings = appState.optJSONObject("settings");
        if (settings != null) {
            String provKey = settings.optString("provider", "nvidia");
            boolean hasKey = !settings.optString("api_key", "").isEmpty()
                    || "bionic".equals(provKey) || "ollama".equals(provKey);
            String modelOverride = settings.optString("custom_model", "").trim();
            String shortModel = modelOverride.contains("/")
                    ? modelOverride.substring(modelOverride.lastIndexOf('/') + 1)
                    : modelOverride;
            String pillRight = !hasKey
                    ? "API Key"
                    : (shortModel.isEmpty() ? providerLabelFor(provKey) : shortModel);
            topCorePill.setText("Mono Core  ·  " + pillRight);
            String persona = settings.optString("simple_persona", "general");
            simplePersonaChip.setText(personaLabelFor(persona) + " ▾");
        }
        renderDrawer();
        renderSimpleChatTab();
        renderHarnessTab();
        if (activeTab == TAB_PROJECTS) renderProjectsTab();
        else if (activeTab == TAB_FILES) renderFilesTab();
        else if (activeTab == TAB_SETTINGS && !skipSettingsRerender) renderSettingsTab();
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

    private void stopTypingAnimation() {
        if (typingTickRunnable != null) {
            uiHandler.removeCallbacks(typingTickRunnable);
            typingTickRunnable = null;
        }
        typingMsgTs = 0L;
        typingShownChars = 0;
        typingFullText = "";
    }

    private void startTypingAnimation(JSONObject msg, boolean isSimple) {
        stopTypingAnimation();
        if (msg == null) return;
        long ts = msg.optLong("ts", 0L);
        String full = msg.optString("content", "");
        if (ts == 0L || full.length() < 6) return;

        typingMsgTs = ts;
        typingFullText = full;
        typingShownChars = 0;
        typingIsSimple = isSimple;
        final int total = full.length();
        final int step = Math.max(4, Math.min(24, total / 50));

        typingTickRunnable = new Runnable() {
            @Override
            public void run() {
                if (typingMsgTs == 0L) return;
                typingShownChars = Math.min(total, typingShownChars + step);
                ChatAdapter targetAdapter = typingIsSimple ? simpleChatAdapter : harnessChatAdapter;
                RecyclerView targetRecycler = typingIsSimple ? simpleChatRecycler : harnessChatRecycler;
                int lastIdx = targetAdapter.getItemCount() - 1;
                if (lastIdx >= 0) {
                    targetAdapter.notifyItemChanged(lastIdx);
                    targetRecycler.scrollToPosition(lastIdx);
                }
                if (typingShownChars < total) {
                    uiHandler.postDelayed(this, 16);
                } else {
                    typingMsgTs = 0L;
                    typingTickRunnable = null;
                    if (lastIdx >= 0) {
                        targetAdapter.notifyItemChanged(lastIdx);
                    }
                }
            }
        };
        uiHandler.postDelayed(typingTickRunnable, 20);
    }

    private void sendSimplePrompt() {
        if (isBusy) return;
        String text = simpleComposerInput.getText().toString().trim();
        if (text.isEmpty()) return;
        stopTypingAnimation();
        simpleComposerInput.setText("");
        pendingUserText = text;
        pendingThinkingLabel = t("Thinking...", "در حال تفکر...");
        pendingIsSimple = true;
        setBusyState(true, t("Mono is thinking...", "مونو در حال تفکر..."));
        renderSimpleChatTab();
        try {
            JSONObject r = new JSONObject();
            r.put("action", "send_simple_message");
            r.put("text", text);
            callRustAsync(r.toString(), resp -> {
                pendingUserText = null;
                setBusyState(false, "");
                if (resp.optBoolean("ok", false)) {
                    startTypingAnimation(resp.optJSONObject("message"), true);
                } else {
                    toast("Error: " + resp.optString("error", "Unknown error"));
                    renderSimpleChatTab();
                }
            });
        } catch (Exception e) {
            pendingUserText = null;
            setBusyState(false, "");
            renderSimpleChatTab();
            toast(e.getMessage());
        }
    }

    private void sendCurrentPrompt() {
        if (isBusy) return;
        String text = composerInput.getText().toString().trim();
        if (text.isEmpty()) return;
        stopTypingAnimation();
        composerInput.setText("");
        pendingUserText = text;
        pendingThinkingLabel = t("Thinking & analyzing workspace...", "در حال تفکر و بررسی پروژه...");
        pendingIsSimple = false;
        setBusyState(true, t("Thinking & inspecting repo...", "در حال تفکر و اجرای هارنس..."));
        renderHarnessTab();
        try {
            JSONObject r = new JSONObject();
            r.put("action", "send_message");
            r.put("text", text);
            callRustAsync(r.toString(), resp -> {
                pendingUserText = null;
                setBusyState(false, "");
                if (resp.optBoolean("ok", false)) {
                    startTypingAnimation(resp.optJSONObject("message"), false);
                } else {
                    toast("Error: " + resp.optString("error", "Unknown error"));
                    renderHarnessTab();
                }
            });
        } catch (Exception e) {
            pendingUserText = null;
            setBusyState(false, "");
            renderHarnessTab();
            toast(e.getMessage());
        }
    }

    private void setBusyState(boolean busy, String label) {
        isBusy = busy;
        boolean hReady = !busy && composerInput != null && composerInput.getText().toString().trim().length() > 0;
        boolean sReady = !busy && simpleComposerInput != null && simpleComposerInput.getText().toString().trim().length() > 0;
        sendBtnWrap.setEnabled(!busy);
        sendBtnWrap.animate().alpha(hReady ? 1f : 0.45f).setDuration(150).setInterpolator(silkyEase).start();
        simpleSendBtnWrap.setEnabled(!busy);
        simpleSendBtnWrap.animate().alpha(sReady ? 1f : 0.45f).setDuration(150).setInterpolator(silkyEase).start();
        busySpinner.setSpinning(busy);
        statusBarText.setText(label);
        busyBanner.setVisibility(busy ? View.VISIBLE : View.GONE);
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
        if (isBusy && pendingIsSimple && pendingUserText != null) {
            try {
                JSONObject u = new JSONObject();
                u.put("role", "user");
                u.put("content", pendingUserText);
                msgs.add(u);
                JSONObject th = new JSONObject();
                th.put("role", "assistant");
                th.put("__thinking", true);
                th.put("content", pendingThinkingLabel);
                msgs.add(th);
            } catch (Exception ignored) {}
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
        hero.setGravity(Gravity.CENTER);
        hero.setPadding(0, dp(18), 0, dp(18));

        FrameLayout logoBadge = new FrameLayout(this);
        logoBadge.setBackground(roundedBg(cCard, cBorderStrong, 32));
        ImageView star = new ImageView(this);
        star.setImageResource(R.drawable.ic_mono_logo);
        star.setColorFilter(cTextPrimary, PorterDuff.Mode.SRC_IN);
        FrameLayout.LayoutParams slp = new FrameLayout.LayoutParams(dp(36), dp(36));
        slp.gravity = Gravity.CENTER;
        logoBadge.addView(star, slp);
        hero.addView(logoBadge, new LinearLayout.LayoutParams(dp(64), dp(64)));

        TextView title = new TextView(this);
        title.setText(t("You’re here!", "اینجا هستی!"));
        title.setTextColor(cTextPrimary);
        title.setTextSize(28f);
        title.setTypeface(Typeface.SERIF, Typeface.NORMAL);
        title.setGravity(Gravity.CENTER);
        title.setPadding(0, dp(12), 0, 0);
        hero.addView(title);
        animateHeroEntranceAndFloat(hero, logoBadge);

        TextView sub = new TextView(this);
        sub.setText(t("Clean, fast everyday chat — zero coding clutter.", "چت‌بات ساده، سریع و خلوت برای گفتگوهای روزمره."));
        sub.setTextColor(cTextSecondary);
        sub.setTextSize(13.2f);
        sub.setGravity(Gravity.CENTER);
        sub.setPadding(dp(12), dp(8), dp(12), dp(18));
        hero.addView(sub);

        LinearLayout chipRow = new LinearLayout(this);
        chipRow.setOrientation(LinearLayout.HORIZONTAL);
        chipRow.setGravity(Gravity.CENTER);
        String[][] starters = {
                {"Write", "Write a concise, polished intro for a minimalist AI app."},
                {"Learn", "Explain metric spaces and accumulation points clearly with an example."},
                {"Summarize", "Summarize the 5 key takeaways of the text I share next."},
                {"Ideas", "Give me 5 fresh, practical project ideas."}
        };
        for (String[] st : starters) {
            TextView chip = new TextView(this);
            chip.setText(st[0]);
            chip.setTextColor(cTextSecondary);
            chip.setTextSize(12f);
            chip.setPadding(dp(12), dp(7), dp(12), dp(7));
            chip.setBackground(rippleRoundedBg(cCard, cBorder, 11));
            attachPressScale(chip);
            final String pr = st[1];
            chip.setOnClickListener(v -> {
                simpleComposerInput.setText(pr);
                sendSimplePrompt();
            });
            LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
            );
            clp.setMargins(dp(3), 0, dp(3), 0);
            chipRow.addView(chip, clp);
        }
        hero.addView(chipRow);
        simpleWelcomeContent.addView(hero);

        JSONArray sChats = appState.optJSONArray("simple_chats");
        if (sChats != null && sChats.length() > 0) {
            TextView recHead = new TextView(this);
            recHead.setText(t("RECENT CHATS", "گفتگوهای اخیر"));
            recHead.setTextColor(cTextMuted);
            recHead.setTextSize(11f);
            recHead.setTypeface(Typeface.DEFAULT_BOLD);
            recHead.setPadding(dp(2), dp(18), 0, dp(8));
            simpleWelcomeContent.addView(recHead);

            for (int i = 0; i < sChats.length(); i++) {
                JSONObject c = sChats.optJSONObject(i);
                if (c == null) continue;
                final String cid = c.optString("id");
                final String ctitle = c.optString("title", "Chat");

                LinearLayout row = new LinearLayout(this);
                row.setGravity(Gravity.CENTER_VERTICAL);
                row.setPadding(dp(13), dp(9), dp(8), dp(9));
                row.setBackground(rippleRoundedBg(cCard, cBorder, 12));

                TextView tv = new TextView(this);
                tv.setText(ctitle);
                tv.setTextColor(cTextPrimary);
                tv.setTextSize(13.4f);
                tv.setSingleLine(true);
                tv.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_simple_chat");
                        r.put("chatId", cid);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                });
                row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                FrameLayout ren = makeCircleIconButton(R.drawable.ic_edit, 28, 14);
                ((ImageView) ren.getChildAt(0)).setColorFilter(cTextMuted, PorterDuff.Mode.SRC_IN);
                ren.setOnClickListener(v -> openRenameSimpleChatDialog(cid, ctitle));
                row.addView(ren);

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

                LinearLayout.LayoutParams rlp = new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                );
                rlp.setMargins(0, 0, 0, dp(7));
                simpleWelcomeContent.addView(row, rlp);
            }
        }
    }

    private void renderHarnessTab() {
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
        if (isBusy && !pendingIsSimple && pendingUserText != null) {
            try {
                JSONObject u = new JSONObject();
                u.put("role", "user");
                u.put("content", pendingUserText);
                msgs.add(u);
                JSONObject th = new JSONObject();
                th.put("role", "assistant");
                th.put("__thinking", true);
                th.put("content", pendingThinkingLabel);
                msgs.add(th);
            } catch (Exception ignored) {}
        }
        if (msgs.isEmpty()) {
            harnessWelcomeScroll.setVisibility(View.VISIBLE);
            harnessChatRecycler.setVisibility(View.GONE);
            renderHarnessWelcome();
        } else {
            harnessWelcomeScroll.setVisibility(View.GONE);
            harnessChatRecycler.setVisibility(View.VISIBLE);
            harnessChatAdapter.setMessages(msgs);
            harnessChatRecycler.scrollToPosition(msgs.size() - 1);
        }
    }

    private void renderHarnessWelcome() {
        harnessWelcomeContent.removeAllViews();

        String activeProjId = appState.isNull("active_project_id") ? "" : appState.optString("active_project_id", "");
        JSONObject scope = getActiveScopeJson();
        String heading = !activeProjId.isEmpty() && scope != null
                ? scope.optString("name", "Project")
                : "MonoAI Harness";
        String subText = !activeProjId.isEmpty() && scope != null && !scope.optString("desc", "").isEmpty()
                ? scope.optString("desc")
                : t("Burnt-black studio for focused reasoning, coding, and project workspaces.",
                    "استودیوی مینیمال برای کدنویسی چندفایلی، دیف دقیق و مدیریت پروژه.");

        LinearLayout hero = new LinearLayout(this);
        hero.setOrientation(LinearLayout.VERTICAL);
        hero.setGravity(Gravity.CENTER);
        hero.setPadding(0, dp(18), 0, dp(18));

        FrameLayout logoBadge = new FrameLayout(this);
        logoBadge.setBackground(roundedBg(cCard, cBorderStrong, 32));
        ImageView star = new ImageView(this);
        star.setImageResource(R.drawable.ic_mono_logo);
        star.setColorFilter(cTextPrimary, PorterDuff.Mode.SRC_IN);
        FrameLayout.LayoutParams slp = new FrameLayout.LayoutParams(dp(38), dp(38));
        slp.gravity = Gravity.CENTER;
        logoBadge.addView(star, slp);
        hero.addView(logoBadge, new LinearLayout.LayoutParams(dp(66), dp(66)));

        TextView title = new TextView(this);
        title.setText(heading);
        title.setTextColor(cTextPrimary);
        title.setTextSize(28f);
        title.setTypeface(Typeface.SERIF, Typeface.BOLD);
        title.setGravity(Gravity.CENTER);
        title.setPadding(0, dp(14), 0, 0);
        hero.addView(title);
        animateHeroEntranceAndFloat(hero, logoBadge);

        TextView sub = new TextView(this);
        sub.setText(subText);
        sub.setTextColor(cTextSecondary);
        sub.setTextSize(13f);
        sub.setGravity(Gravity.CENTER);
        sub.setPadding(dp(14), dp(8), dp(14), dp(18));
        hero.addView(sub);

        // Chips matching monoai.html (.suggestion-chips)
        String[][] row1 = {
                {"Build app", "Build a clean modular app with full error handling."},
                {"/plan", "/plan Design a clean architecture before writing code."},
                {"/review", "/review Audit all files in the workspace for bugs."}
        };
        String[][] row2 = {
                {"/init MONO.md", "/init Create a strict MONO.md coding standard."},
                {"/fix Auto-heal", "/fix Inspect workspace files and fix any issues."}
        };
        hero.addView(makeChipRow(row1));
        View gap = new View(this);
        hero.addView(gap, new LinearLayout.LayoutParams(1, dp(7)));
        hero.addView(makeChipRow(row2));
        harnessWelcomeContent.addView(hero);

        // Project chats list below welcome when inside a project
        if (!activeProjId.isEmpty()) {
            JSONArray chats = appState.optJSONArray("chats");
            if (chats != null) {
                boolean addedHeader = false;
                for (int i = 0; i < chats.length(); i++) {
                    JSONObject c = chats.optJSONObject(i);
                    if (c == null) continue;
                    String cpid = c.isNull("project_id") ? "" : c.optString("project_id", "");
                    if (!activeProjId.equals(cpid)) continue;
                    if (!addedHeader) {
                        addedHeader = true;
                        TextView chH = new TextView(this);
                        chH.setText(t("CHATS IN THIS PROJECT", "گفتگوهای این پروژه"));
                        chH.setTextColor(cTextMuted);
                        chH.setTextSize(11f);
                        chH.setTypeface(Typeface.DEFAULT_BOLD);
                        chH.setPadding(dp(2), dp(22), 0, dp(8));
                        harnessWelcomeContent.addView(chH);
                    }
                    final String cid = c.optString("id");
                    final String ctitle = c.optString("title", "Project chat");
                    LinearLayout row = new LinearLayout(this);
                    row.setGravity(Gravity.CENTER_VERTICAL);
                    row.setPadding(dp(13), dp(9), dp(8), dp(9));
                    row.setBackground(rippleRoundedBg(cCard, cBorder, 12));

                    TextView tv = new TextView(this);
                    tv.setText(ctitle);
                    tv.setTextColor(cTextPrimary);
                    tv.setTextSize(13.4f);
                    tv.setSingleLine(true);
                    tv.setOnClickListener(v -> {
                        try {
                            JSONObject r = new JSONObject();
                            r.put("action", "select_chat");
                            r.put("chatId", cid);
                            callRustAsync(r.toString(), null);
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

                    LinearLayout.LayoutParams rlp = new LinearLayout.LayoutParams(
                            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                    );
                    rlp.setMargins(0, 0, 0, dp(7));
                    harnessWelcomeContent.addView(row, rlp);
                }
            }
        }
    }

    private void animateHeroEntranceAndFloat(View container, View floatTarget) {
        container.setLayerType(View.LAYER_TYPE_HARDWARE, null);
        container.setAlpha(0f);
        container.setTranslationY(dp(18));
        container.animate()
                .alpha(1f)
                .translationY(0f)
                .setDuration(480)
                .setInterpolator(silkyEase)
                .withEndAction(() -> container.setLayerType(View.LAYER_TYPE_NONE, null))
                .start();

        if (heroFloatAnim != null) heroFloatAnim.cancel();
        if (heroScaleXAnim != null) heroScaleXAnim.cancel();
        if (heroScaleYAnim != null) heroScaleYAnim.cancel();

        AccelerateDecelerateInterpolator breath = new AccelerateDecelerateInterpolator();
        heroFloatAnim = ObjectAnimator.ofFloat(floatTarget, "translationY", -dp(4), dp(4));
        heroFloatAnim.setDuration(2500);
        heroFloatAnim.setRepeatMode(ValueAnimator.REVERSE);
        heroFloatAnim.setRepeatCount(ValueAnimator.INFINITE);
        heroFloatAnim.setInterpolator(breath);
        heroFloatAnim.start();

        heroScaleXAnim = ObjectAnimator.ofFloat(floatTarget, "scaleX", 0.985f, 1.02f);
        heroScaleXAnim.setDuration(2500);
        heroScaleXAnim.setRepeatMode(ValueAnimator.REVERSE);
        heroScaleXAnim.setRepeatCount(ValueAnimator.INFINITE);
        heroScaleXAnim.setInterpolator(breath);
        heroScaleXAnim.start();

        heroScaleYAnim = ObjectAnimator.ofFloat(floatTarget, "scaleY", 0.985f, 1.02f);
        heroScaleYAnim.setDuration(2500);
        heroScaleYAnim.setRepeatMode(ValueAnimator.REVERSE);
        heroScaleYAnim.setRepeatCount(ValueAnimator.INFINITE);
        heroScaleYAnim.setInterpolator(breath);
        heroScaleYAnim.start();
    }

    private LinearLayout makeChipRow(String[][] items) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER);
        for (int i = 0; i < items.length; i++) {
            String[] it = items[i];
            TextView chip = new TextView(this);
            chip.setText(it[0]);
            chip.setTextColor(cTextSecondary);
            chip.setTextSize(12.2f);
            chip.setGravity(Gravity.CENTER);
            chip.setMinHeight(dp(34));
            chip.setPadding(dp(14), dp(7), dp(14), dp(7));
            chip.setBackground(rippleRoundedBg(cCard, cBorder, 14));
            attachPressScale(chip);
            chip.setAlpha(0f);
            chip.setTranslationY(dp(10));
            chip.animate().alpha(1f).translationY(0f)
                    .setStartDelay(80L + i * 55L)
                    .setDuration(300)
                    .setInterpolator(silkyEase)
                    .start();
            final String pr = it[1];
            chip.setOnClickListener(v -> {
                composerInput.setText(pr);
                sendCurrentPrompt();
            });
            LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
            );
            clp.setMargins(dp(4), 0, dp(4), 0);
            row.addView(chip, clp);
        }
        return row;
    }

    private void renderProjectsTab() {
        projectsTabContent.removeAllViews();

        LinearLayout header = new LinearLayout(this);
        header.setGravity(Gravity.CENTER_VERTICAL);
        TextView h = new TextView(this);
        h.setText(t("Projects", "پروژه‌ها"));
        h.setTextColor(cTextPrimary);
        h.setTextSize(24f);
        h.setTypeface(Typeface.SERIF, Typeface.NORMAL);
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
                JSONObject pf = p.optJSONObject("files");
                int fc = pf != null ? pf.length() : 0;

                LinearLayout card = makeCardContainer();
                if (active) card.setBackground(roundedBg(cCard, cBorderStrong, 15));
                LinearLayout top = new LinearLayout(this);
                top.setGravity(Gravity.CENTER_VERTICAL);

                FrameLayout starBtn = makeCircleIconButton(
                        p.optBoolean("starred") ? R.drawable.ic_star_filled : R.drawable.ic_star, 28, 15
                );
                ((ImageView) starBtn.getChildAt(0)).setColorFilter(
                        p.optBoolean("starred") ? cAccent : cTextMuted, PorterDuff.Mode.SRC_IN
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
                title.setTextSize(14.8f);
                title.setTypeface(Typeface.DEFAULT_BOLD);
                title.setPadding(dp(6), 0, dp(6), 0);
                title.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_project");
                        r.put("projectId", pid);
                        callRustAsync(r.toString(), null);
                        switchTab(TAB_HARNESS);
                    } catch (Exception ignored) {}
                });
                top.addView(title, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                FrameLayout editBtn = makeCircleIconButton(R.drawable.ic_edit, 28, 14);
                ((ImageView) editBtn.getChildAt(0)).setColorFilter(cTextSecondary, PorterDuff.Mode.SRC_IN);
                editBtn.setOnClickListener(v -> openProjectDialog(p));
                top.addView(editBtn);

                FrameLayout delBtn = makeCircleIconButton(R.drawable.ic_trash, 28, 14);
                ((ImageView) delBtn.getChildAt(0)).setColorFilter(cErr, PorterDuff.Mode.SRC_IN);
                delBtn.setOnClickListener(v -> confirmDeleteProject(pid, pname));
                top.addView(delBtn);

                card.addView(top);

                TextView desc = new TextView(this);
                desc.setText(p.optString("desc", "No description"));
                desc.setTextColor(cTextSecondary);
                desc.setTextSize(12.3f);
                desc.setPadding(dp(6), dp(4), dp(6), 0);
                card.addView(desc);

                TextView meta = new TextView(this);
                meta.setText(fc + " files");
                meta.setTextColor(cTextMuted);
                meta.setTextSize(11f);
                meta.setPadding(dp(6), dp(6), dp(6), 0);
                card.addView(meta);

                LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                );
                clp.setMargins(0, dp(10), 0, 0);
                projectsTabContent.addView(card, clp);
            }
        }

        // General Chats List
        TextView chHead = new TextView(this);
        chHead.setText(t("CHATS", "گفتگوها"));
        chHead.setTextColor(cTextMuted);
        chHead.setTextSize(11f);
        chHead.setTypeface(Typeface.DEFAULT_BOLD);
        chHead.setPadding(dp(2), dp(20), 0, dp(8));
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
                row.setPadding(dp(4), dp(6), dp(4), dp(6));

                TextView tv = new TextView(this);
                tv.setText("○  " + ctitle);
                tv.setTextColor(cTextPrimary);
                tv.setTextSize(13.4f);
                tv.setSingleLine(true);
                tv.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_chat");
                        r.put("chatId", cid);
                        callRustAsync(r.toString(), null);
                        switchTab(TAB_HARNESS);
                    } catch (Exception ignored) {}
                });
                row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                FrameLayout ren = makeCircleIconButton(R.drawable.ic_edit, 28, 14);
                ((ImageView) ren.getChildAt(0)).setColorFilter(cTextMuted, PorterDuff.Mode.SRC_IN);
                ren.setOnClickListener(v -> openRenameChatDialog(cid, ctitle));
                row.addView(ren);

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
                listCard.addView(row);
            }
            projectsTabContent.addView(listCard);
        } else {
            TextView empty = new TextView(this);
            empty.setText(t("No chats yet.", "هنوز گفتگویی ذخیره نشده است."));
            empty.setTextColor(cTextMuted);
            empty.setTextSize(12.5f);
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
        h.setText(t("Files & MONO.md", "فایل‌ها و MONO.md"));
        h.setTextColor(cTextPrimary);
        h.setTextSize(23f);
        h.setTypeface(Typeface.SERIF, Typeface.NORMAL);
        header.addView(h, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        Button newF = makeAccentButton(t("+ File", "+ فایل"));
        newF.setOnClickListener(v -> openFileEditorDialog("module.rs", ""));
        header.addView(newF);
        filesTabContent.addView(header);

        // MONO.md Card
        LinearLayout monoCard = makeCardContainer();
        TextView mlbl = new TextView(this);
        mlbl.setText(t("MONO.md (Project Instructions)", "MONO.md (قوانین پروژه)"));
        mlbl.setTextColor(cTextPrimary);
        mlbl.setTextSize(13.5f);
        mlbl.setTypeface(Typeface.DEFAULT_BOLD);
        monoCard.addView(mlbl);

        EditText instrEd = makeInput(scope != null ? scope.optString("instructions", "") : "", t("Define coding rules...", "قوانین پروژه..."));
        instrEd.setSingleLine(false);
        instrEd.setMinLines(3);
        monoCard.addView(instrEd);

        LinearLayout mBtnRow = new LinearLayout(this);
        mBtnRow.setOrientation(LinearLayout.HORIZONTAL);
        Button saveMono = makeAccentButton(t("Save MONO.md", "ذخیره MONO.md"));
        saveMono.setOnClickListener(v -> {
            try {
                JSONObject r = new JSONObject();
                r.put("action", "update_knowledge");
                r.put("instructions", instrEd.getText().toString());
                r.put("notes", scope != null ? scope.optString("notes", "") : "");
                callRustAsync(r.toString(), null);
                toast(t("MONO.md saved", "ذخیره شد"));
            } catch (Exception ignored) {}
        });
        mBtnRow.addView(saveMono);

        Button diffBtn = makeSecondaryButton(t("View Diff", "مشاهده Diff"));
        diffBtn.setOnClickListener(v -> openDiffDialog());
        LinearLayout.LayoutParams dfLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        dfLp.setMarginStart(dp(8));
        mBtnRow.addView(diffBtn, dfLp);
        monoCard.addView(mBtnRow);

        LinearLayout.LayoutParams mLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        mLp.setMargins(0, dp(12), 0, dp(12));
        filesTabContent.addView(monoCard, mLp);

        // Files List
        LinearLayout filesCard = makeCardContainer();
        TextView flbl = new TextView(this);
        flbl.setText(t("Files", "فایل‌ها") + " (" + files.length() + ")");
        flbl.setTextColor(cTextPrimary);
        flbl.setTextSize(13.5f);
        flbl.setTypeface(Typeface.DEFAULT_BOLD);
        flbl.setPadding(0, 0, 0, dp(6));
        filesCard.addView(flbl);

        Iterator<String> it = files.keys();
        while (it.hasNext()) {
            final String fname = it.next();
            final String fbody = files.optString(fname, "");
            LinearLayout row = new LinearLayout(this);
            row.setGravity(Gravity.CENTER_VERTICAL);
            row.setPadding(dp(11), dp(8), dp(8), dp(8));
            row.setBackground(rippleRoundedBg(cElevated, cBorder, 10));

            TextView tv = new TextView(this);
            tv.setText(fname);
            tv.setTextColor(cTextPrimary);
            tv.setTypeface(Typeface.MONOSPACE);
            tv.setTextSize(12.2f);
            tv.setOnClickListener(v -> openFileEditorDialog(fname, fbody));
            row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

            FrameLayout delBtn = makeCircleIconButton(R.drawable.ic_trash, 26, 14);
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
            rlp.setMargins(0, dp(5), 0, 0);
            filesCard.addView(row, rlp);
        }
        filesTabContent.addView(filesCard);
    }

    private void renderSettingsTab() {
        settingsTabContent.removeAllViews();
        JSONObject s = appState.optJSONObject("settings");
        if (s == null) s = new JSONObject();

        TextView h = new TextView(this);
        h.setText(t("Mono Core · Settings", "تنظیمات هسته Mono"));
        h.setTextColor(cTextPrimary);
        h.setTextSize(23f);
        h.setTypeface(Typeface.SERIF, Typeface.NORMAL);
        h.setPadding(0, 0, 0, dp(12));
        settingsTabContent.addView(h);

        // Card 1: Theme & Persian RTL
        LinearLayout appCard = makeCardContainer();
        appCard.addView(makeToggleRow(
                t("Burnt Black Dark Theme", "تم مشکی سوخته (پیش‌فرض)"),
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

        // Card 2: API Engine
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

        apiCard.addView(makeFieldLabel("Base URL"));
        EditText urlInput = makeInput(s.optString("base_url", PROVIDER_URLS[selIdx]), "https://...");
        apiCard.addView(urlInput);

        apiCard.addView(makeFieldLabel(t("Backend Model ID (optional)", "شناسه مدل دلخواه (اختیاری)")));
        EditText modelInput = makeInput(s.optString("custom_model", ""), "e.g., qwen/qwen2.5-coder-32b-instruct");
        apiCard.addView(modelInput);

        final boolean[] suppressSpinner = {false};
        provSpinner.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener() {
            boolean first = true;
            @Override public void onItemSelected(AdapterView<?> parent, View view, int pos, long id) {
                if (first) { first = false; return; }
                if (suppressSpinner[0]) { suppressSpinner[0] = false; return; }
                urlInput.setText(PROVIDER_URLS[pos]);
            }
            @Override public void onNothingSelected(AdapterView<?> parent) {}
        });

        keyInput.addTextChangedListener(new TextWatcher() {
            @Override public void beforeTextChanged(CharSequence cs, int a, int b, int c) {}
            @Override public void onTextChanged(CharSequence cs, int a, int b, int c) {}
            @Override public void afterTextChanged(Editable e) {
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
                            suppressSpinner[0] = true;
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

        Button testBtn = makeSecondaryButton(t("Fetch Models", "دریافت مدل‌ها"));
        testBtn.setOnClickListener(v -> {
            testStatus.setText(t("Connecting via Rust TLS...", "در حال اتصال..."));
            testStatus.setTextColor(cWarn);
            modelsBox.removeAllViews();
            try {
                final int idx = provSpinner.getSelectedItemPosition();
                final String provKey = PROVIDER_KEYS[idx];
                final String apiKeyVal = keyInput.getText().toString().trim();
                final String baseUrlVal = urlInput.getText().toString().trim();
                JSONObject req = new JSONObject();
                req.put("action", "fetch_models");
                req.put("provider", provKey);
                req.put("apiKey", apiKeyVal);
                req.put("baseUrl", baseUrlVal);
                callRustAsync(req.toString(), resp -> {
                    if (resp.optBoolean("ok", false)) {
                        JSONArray arr = resp.optJSONArray("models");
                        int len = arr != null ? arr.length() : 0;
                        testStatus.setText(t("Connected! Tap a model (auto-saves):", "متصل شد! روی یک مدل بزنید (ذخیره خودکار):") + " (" + len + ")");
                        testStatus.setTextColor(cOk);

                        // Auto-save provider + key + baseUrl immediately on successful connection!
                        try {
                            JSONObject saveReq = new JSONObject();
                            saveReq.put("action", "save_settings");
                            saveReq.put("provider", provKey);
                            saveReq.put("apiKey", apiKeyVal);
                            saveReq.put("baseUrl", baseUrlVal);
                            String curM = modelInput.getText().toString().trim();
                            if (curM.isEmpty() && arr != null && len > 0) {
                                curM = arr.optString(0);
                                modelInput.setText(curM);
                            }
                            saveReq.put("customModel", curM);
                            callRustAsync(saveReq.toString(), null, true);
                        } catch (Exception ignored) {}

                        if (arr != null) {
                            final List<TextView> chips = new ArrayList<>();
                            final String activeModel = modelInput.getText().toString().trim();
                            for (int i = 0; i < Math.min(len, 24); i++) {
                                final String mId = arr.optString(i);
                                TextView chip = new TextView(this);
                                boolean isCur = mId.equals(activeModel);
                                chip.setText((isCur ? "✓  " : "") + mId);
                                chip.setTextColor(isCur ? cOk : cTextPrimary);
                                chip.setTextSize(11.5f);
                                chip.setTypeface(Typeface.MONOSPACE);
                                chip.setPadding(dp(10), dp(8), dp(10), dp(8));
                                chip.setBackground(rippleRoundedBg(isCur ? cActive : cElevated, isCur ? cOk : cBorder, 9));
                                chip.setTag(mId);
                                chips.add(chip);

                                chip.setOnClickListener(cv -> {
                                    modelInput.setText(mId);
                                    for (TextView other : chips) {
                                        String oid = String.valueOf(other.getTag());
                                        boolean sel = oid.equals(mId);
                                        other.setText((sel ? "✓  " : "") + oid);
                                        other.setTextColor(sel ? cOk : cTextPrimary);
                                        other.setBackground(rippleRoundedBg(sel ? cActive : cElevated, sel ? cOk : cBorder, 9));
                                    }
                                    // Immediately save provider + key + baseUrl + selected model to Rust!
                                    try {
                                        int curIdx = provSpinner.getSelectedItemPosition();
                                        JSONObject sr = new JSONObject();
                                        sr.put("action", "save_settings");
                                        sr.put("provider", PROVIDER_KEYS[curIdx]);
                                        sr.put("apiKey", keyInput.getText().toString().trim());
                                        sr.put("baseUrl", urlInput.getText().toString().trim());
                                        sr.put("customModel", mId);
                                        callRustAsync(sr.toString(), null, true);
                                        toast(t("Saved model: ", "مدل ذخیره شد: ") + mId);
                                    } catch (Exception ignored) {}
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
                }, true);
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
                toast(t("Settings saved", "ذخیره شد"));
            } catch (Exception ignored) {}
        });
        LinearLayout.LayoutParams sLp = new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        sLp.setMarginStart(dp(8));
        btnRow.addView(saveBtn, sLp);

        apiCard.addView(btnRow);
        apiCard.addView(testStatus);
        apiCard.addView(modelsBox);
        settingsTabContent.addView(apiCard, cardMargin);

        // Card 3: Steppers
        LinearLayout tuneCard = makeCardContainer();
        int curSteps = s.optInt("max_steps", 8);
        double curTemp = s.optDouble("temperature", 0.3);
        tuneCard.addView(makeStepperRow(
                t("Max Agent Steps", "حداکثر مراحل ایجنت"),
                String.valueOf(curSteps),
                () -> saveIntSetting("maxSteps", Math.max(1, curSteps - 1)),
                () -> saveIntSetting("maxSteps", Math.min(15, curSteps + 1))
        ));
        tuneCard.addView(makeDivider());
        tuneCard.addView(makeStepperRow(
                t("Temperature", "خلاقیت (Temperature)"),
                String.format(Locale.US, "%.1f", curTemp),
                () -> saveDoubleSetting("temperature", Math.max(0.0, Math.round((curTemp - 0.1) * 10.0) / 10.0)),
                () -> saveDoubleSetting("temperature", Math.min(1.2, Math.round((curTemp + 0.1) * 10.0) / 10.0))
        ));
        LinearLayout.LayoutParams tMargin = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        tMargin.setMargins(0, dp(12), 0, 0);
        settingsTabContent.addView(tuneCard, tMargin);

        // Card 4: Plugins
        LinearLayout plugCard = makeCardContainer();
        TextView pHead = new TextView(this);
        pHead.setText(t("Harness Plugins", "افزونه‌های هارنس"));
        pHead.setTextColor(cTextPrimary);
        pHead.setTextSize(13.8f);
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
        plugCard.addView(makeToggleRow(t("Persian / English Bilingual", "دوزبانه فارسی و انگلیسی"), s.optBoolean("bilingual_plugin", true), v -> saveBoolSetting("bilingual", v)));
        plugCard.addView(makeDivider());
        plugCard.addView(makeToggleRow(t("Math & Algorithm Rigor", "دقت ریاضی و الگوریتمی"), s.optBoolean("math_plugin", false), v -> saveBoolSetting("math", v)));

        LinearLayout.LayoutParams pMargin = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        pMargin.setMargins(0, dp(12), 0, 0);
        settingsTabContent.addView(plugCard, pMargin);
    }

    private void saveIntSetting(String k, int v) {
        try {
            JSONObject r = new JSONObject();
            r.put("action", "save_settings");
            r.put(k, v);
            callRustAsync(r.toString(), null);
        } catch (Exception ignored) {}
    }

    private void saveDoubleSetting(String k, double v) {
        try {
            JSONObject r = new JSONObject();
            r.put("action", "save_settings");
            r.put(k, v);
            callRustAsync(r.toString(), null);
        } catch (Exception ignored) {}
    }

    private void renderDrawer() {
        drawerNavBox.removeAllViews();
        drawerProjectsBox.removeAllViews();
        drawerChatsBox.removeAllViews();
        drawerSimpleChatsBox.removeAllViews();

        // Quick Nav links (Library + Simple Chat)
        LinearLayout libRow = makeDrawerIconRow(R.drawable.ic_library, t("Your library", "کتابخانه"));
        libRow.setOnClickListener(v -> {
            drawerLayout.closeDrawer(GravityCompat.START);
            openLibraryDialog();
        });
        drawerNavBox.addView(libRow);

        LinearLayout plugRow = makeDrawerIconRow(R.drawable.ic_plugins, t("Plugins", "افزونه‌ها"));
        plugRow.setOnClickListener(v -> {
            drawerLayout.closeDrawer(GravityCompat.START);
            switchTab(TAB_SETTINGS);
        });
        drawerNavBox.addView(plugRow);

        // PROJECTS BAR
        drawerProjectsBox.addView(makeSectionLabel(t("PROJECTS", "پروژه‌ها")));
        String activeProjId = appState.isNull("active_project_id") ? "" : appState.optString("active_project_id", "");
        JSONArray projects = appState.optJSONArray("projects");
        if (projects != null) {
            for (int i = 0; i < projects.length(); i++) {
                JSONObject p = projects.optJSONObject(i);
                if (p == null) continue;
                final String pid = p.optString("id");
                boolean active = pid.equals(activeProjId);
                TextView tv = new TextView(this);
                tv.setText((p.optBoolean("starred") ? "★ " : "◫ ") + p.optString("name", "Project"));
                tv.setTextColor(active ? cTextPrimary : cTextSecondary);
                tv.setTextSize(13f);
                tv.setPadding(dp(10), dp(7), dp(10), dp(7));
                tv.setBackground(rippleRoundedBg(active ? cActive : Color.TRANSPARENT, Color.TRANSPARENT, 9));
                tv.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_project");
                        r.put("projectId", pid);
                        callRustAsync(r.toString(), null);
                        drawerLayout.closeDrawer(GravityCompat.START);
                        switchTab(TAB_HARNESS);
                    } catch (Exception ignored) {}
                });
                drawerProjectsBox.addView(tv);
            }
        }

        // CHATS BAR
        drawerChatsBox.addView(makeSectionLabel(t("CHATS", "گفتگوها")));
        String activeChatId = appState.isNull("active_chat_id") ? "" : appState.optString("active_chat_id", "");
        JSONArray chats = appState.optJSONArray("chats");
        if (chats != null) {
            for (int i = 0; i < Math.min(chats.length(), 10); i++) {
                JSONObject c = chats.optJSONObject(i);
                if (c == null) continue;
                final String cid = c.optString("id");
                boolean active = (activeTab == TAB_HARNESS) && cid.equals(activeChatId);
                LinearLayout row = new LinearLayout(this);
                row.setGravity(Gravity.CENTER_VERTICAL);
                row.setPadding(dp(10), dp(5), dp(4), dp(5));
                row.setBackground(rippleRoundedBg(active ? cActive : Color.TRANSPARENT, Color.TRANSPARENT, 9));
                TextView tv = new TextView(this);
                tv.setText("○ " + c.optString("title", "Chat"));
                tv.setTextColor(active ? cTextPrimary : cTextSecondary);
                tv.setTextSize(12.6f);
                tv.setSingleLine(true);
                tv.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_chat");
                        r.put("chatId", cid);
                        callRustAsync(r.toString(), null);
                        drawerLayout.closeDrawer(GravityCompat.START);
                        switchTab(TAB_HARNESS);
                    } catch (Exception ignored) {}
                });
                row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
                FrameLayout del = makeCircleIconButton(R.drawable.ic_trash, 26, 13);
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

        // SIMPLE CHATS BAR
        drawerSimpleChatsBox.addView(makeSectionLabel(t("SIMPLE CHATS", "چت‌های ساده")));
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
                row.setPadding(dp(10), dp(5), dp(4), dp(5));
                row.setBackground(rippleRoundedBg(active ? cActive : Color.TRANSPARENT, Color.TRANSPARENT, 9));
                TextView tv = new TextView(this);
                tv.setText("○ " + c.optString("title", "Simple Chat"));
                tv.setTextColor(active ? cTextPrimary : cTextSecondary);
                tv.setTextSize(12.6f);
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
                FrameLayout del = makeCircleIconButton(R.drawable.ic_trash, 26, 13);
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
        }
    }

    private LinearLayout makeDrawerIconRow(int iconRes, String label) {
        LinearLayout row = new LinearLayout(this);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(dp(10), dp(8), dp(10), dp(8));
        row.setBackground(rippleRoundedBg(Color.TRANSPARENT, Color.TRANSPARENT, 9));
        ImageView iv = new ImageView(this);
        iv.setImageResource(iconRes);
        iv.setColorFilter(cTextSecondary, PorterDuff.Mode.SRC_IN);
        LinearLayout.LayoutParams ilp = new LinearLayout.LayoutParams(dp(16), dp(16));
        ilp.setMarginEnd(dp(10));
        row.addView(iv, ilp);
        TextView tv = new TextView(this);
        tv.setText(label);
        tv.setTextColor(cTextSecondary);
        tv.setTextSize(13f);
        row.addView(tv);
        return row;
    }

    private TextView makeSectionLabel(String txt) {
        TextView tv = new TextView(this);
        tv.setText(txt);
        tv.setTextColor(cTextMuted);
        tv.setTextSize(10.5f);
        tv.setTypeface(Typeface.DEFAULT_BOLD);
        tv.setPadding(dp(6), dp(4), 0, dp(4));
        return tv;
    }

    private void openLibraryDialog() {
        JSONArray lib = appState.optJSONArray("library");
        ScrollView sv = new ScrollView(this);
        sv.setBackgroundColor(cStrong);
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setPadding(dp(14), dp(12), dp(14), dp(12));
        sv.addView(box);

        if (lib == null || lib.length() == 0) {
            TextView empty = new TextView(this);
            empty.setText(t("No saved items yet. Tap Save on any MonoAI message.", "موردی ذخیره نشده. روی Save کنار پاسخ‌ها بزنید."));
            empty.setTextColor(cTextMuted);
            box.addView(empty);
        } else {
            for (int i = 0; i < lib.length(); i++) {
                JSONObject it = lib.optJSONObject(i);
                if (it == null) continue;
                final String id = it.optString("id");
                final String content = it.optString("content", "");
                LinearLayout card = makeCardContainer();
                TextView title = new TextView(this);
                title.setText(it.optString("title", "Saved note"));
                title.setTextColor(cTextPrimary);
                title.setTypeface(Typeface.DEFAULT_BOLD);
                card.addView(title);
                TextView preview = new TextView(this);
                preview.setText(content.length() > 180 ? content.substring(0, 180) + "..." : content);
                preview.setTextColor(cTextSecondary);
                preview.setTextSize(12f);
                card.addView(preview);
                LinearLayout actRow = new LinearLayout(this);
                actRow.setPadding(0, dp(6), 0, 0);
                Button copy = makeSecondaryButton(t("Copy", "کپی"));
                copy.setOnClickListener(v -> copyToClipboard(content));
                actRow.addView(copy);
                Button del = makeSecondaryButton(t("Delete", "حذف"));
                del.setTextColor(cErr);
                del.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "delete_library");
                        r.put("id", id);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                });
                LinearLayout.LayoutParams dlp = new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
                );
                dlp.setMarginStart(dp(6));
                actRow.addView(del, dlp);
                card.addView(actRow);
                LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                );
                clp.setMargins(0, 0, 0, dp(8));
                box.addView(card, clp);
            }
        }

        new AlertDialog.Builder(this)
                .setTitle(t("Your library", "کتابخانه"))
                .setView(sv)
                .setPositiveButton(t("Close", "بستن"), null)
                .show();
    }

    private LinearLayout makeToggleRow(String label, boolean checked, AuraToggleSwitch.OnCheckedChangeListener onChange) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(0, dp(7), 0, dp(7));
        TextView tv = new TextView(this);
        tv.setText(label);
        tv.setTextColor(cTextPrimary);
        tv.setTextSize(13.4f);
        row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        AuraToggleSwitch sw = new AuraToggleSwitch(this);
        sw.setTrackColors(cAccent, cBorderStrong);
        sw.setThumbColors(cAccentFg, cTextSecondary);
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
        tv.setTextSize(13.4f);
        row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        TextView minus = new TextView(this);
        minus.setText("−");
        minus.setTextColor(cTextPrimary);
        minus.setTextSize(15f);
        minus.setGravity(Gravity.CENTER);
        minus.setBackground(rippleRoundedBg(cSubtle, cBorder, 9));
        minus.setOnClickListener(v -> onDec.run());
        row.addView(minus, new LinearLayout.LayoutParams(dp(30), dp(30)));

        TextView val = new TextView(this);
        val.setText(valText);
        val.setTextColor(cTextPrimary);
        val.setTextSize(14.5f);
        val.setTypeface(Typeface.DEFAULT_BOLD);
        val.setPadding(dp(12), 0, dp(12), 0);
        row.addView(val);

        TextView plus = new TextView(this);
        plus.setText("+");
        plus.setTextColor(cTextPrimary);
        plus.setTextSize(15f);
        plus.setGravity(Gravity.CENTER);
        plus.setBackground(rippleRoundedBg(cSubtle, cBorder, 9));
        plus.setOnClickListener(v -> onInc.run());
        row.addView(plus, new LinearLayout.LayoutParams(dp(30), dp(30)));
        return row;
    }

    private View makeDivider() {
        View d = new View(this);
        d.setBackgroundColor(cBorder);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(1));
        lp.setMargins(0, dp(2), 0, dp(2));
        d.setLayoutParams(lp);
        return d;
    }

    private LinearLayout makeCardContainer() {
        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setBackground(roundedBg(cCard, cBorder, 15));
        card.setPadding(dp(14), dp(12), dp(14), dp(12));
        return card;
    }

    private Button makeAccentButton(String text) {
        Button b = new Button(this);
        b.setText(text);
        b.setAllCaps(false);
        b.setStateListAnimator(null);
        b.setElevation(0f);
        b.setTextColor(cAccentFg);
        b.setTextSize(12.6f);
        b.setTypeface(Typeface.DEFAULT_BOLD);
        b.setGravity(Gravity.CENTER);
        b.setBackground(rippleRoundedBg(cAccent, Color.TRANSPARENT, 12));
        b.setPadding(dp(16), dp(8), dp(16), dp(8));
        b.setMinHeight(dp(38));
        b.setMinimumHeight(dp(38));
        attachPressScale(b);
        return b;
    }

    private Button makeSecondaryButton(String text) {
        Button b = new Button(this);
        b.setText(text);
        b.setAllCaps(false);
        b.setStateListAnimator(null);
        b.setElevation(0f);
        b.setTextColor(cTextPrimary);
        b.setTextSize(12.6f);
        b.setGravity(Gravity.CENTER);
        b.setBackground(rippleRoundedBg(cSubtle, cBorder, 12));
        b.setPadding(dp(16), dp(8), dp(16), dp(8));
        b.setMinHeight(dp(38));
        b.setMinimumHeight(dp(38));
        attachPressScale(b);
        return b;
    }

    private TextView makeFieldLabel(String txt) {
        TextView tv = new TextView(this);
        tv.setText(txt);
        tv.setTextColor(cTextSecondary);
        tv.setTextSize(11.8f);
        tv.setPadding(0, dp(8), 0, dp(4));
        return tv;
    }

    private EditText makeInput(String val, String hint) {
        EditText ed = new EditText(this);
        ed.setText(val);
        ed.setHint(hint);
        ed.setTextColor(cTextPrimary);
        ed.setHintTextColor(cTextMuted);
        ed.setTextSize(13.2f);
        ed.setPadding(dp(11), dp(9), dp(11), dp(9));
        ed.setBackground(roundedBg(cElevated, cBorder, 10));
        ed.setTextDirection(View.TEXT_DIRECTION_ANY_RTL);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        lp.setMargins(0, dp(2), 0, dp(6));
        ed.setLayoutParams(lp);
        return ed;
    }

    private void openFileEditorDialog(String initPath, String initContent) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setBackgroundColor(cStrong);
        box.setPadding(dp(14), dp(12), dp(14), dp(12));
        EditText pathEd = makeInput(initPath, "File path (e.g. main.rs)");
        EditText bodyEd = makeInput(initContent, "Code...");
        bodyEd.setSingleLine(false);
        bodyEd.setMinLines(10);
        bodyEd.setTypeface(Typeface.MONOSPACE);
        bodyEd.setTextSize(12.2f);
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
                        toast("Saved");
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
            tv.setTextSize(11.3f);
            tv.setTextDirection(View.TEXT_DIRECTION_LTR);
            tv.setPadding(dp(14), dp(12), dp(14), dp(12));
            sv.addView(tv);
            new AlertDialog.Builder(this)
                    .setTitle(t("Workspace Diff", "تغییرات"))
                    .setView(sv)
                    .setNeutralButton(t("Restore Checkpoint", "بازگشت چک‌پوینت"), (d, w) ->
                            callRustAsync("{\"action\":\"restore_checkpoint\",\"checkpointId\":\"\"}", r -> toast("Restored")))
                    .setPositiveButton(t("Close", "بستن"), null)
                    .show();
        });
    }

    private void openProjectDialog(JSONObject existing) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setBackgroundColor(cStrong);
        box.setPadding(dp(14), dp(12), dp(14), dp(12));
        EditText nameEd = makeInput(existing != null ? existing.optString("name", "") : "", t("Project name", "نام پروژه"));
        EditText descEd = makeInput(existing != null ? existing.optString("desc", "") : "", t("Description", "توضیح"));
        EditText instrEd = makeInput(existing != null ? existing.optString("instructions", "") : "Keep code modular and clean.", "MONO.md rules");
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
                .setMessage("Delete \"" + pname + "\"?")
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
        EditText ed = makeInput(curTitle, "Title");
        new AlertDialog.Builder(this)
                .setTitle(t("Rename Chat", "تغییر نام"))
                .setView(ed)
                .setPositiveButton(t("Save", "ذخیره"), (d, w) -> {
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

    private void openRenameSimpleChatDialog(String cid, String curTitle) {
        EditText ed = makeInput(curTitle, "Title");
        new AlertDialog.Builder(this)
                .setTitle(t("Rename Chat", "تغییر نام"))
                .setView(ed)
                .setPositiveButton(t("Save", "ذخیره"), (d, w) -> {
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
            cm.setPrimaryClip(ClipData.newPlainText("MonoAI", txt));
            toast(t("Copied", "کپی شد"));
        }
    }

    // Markdown Prose + #09090C Code Block Card matching monoai.html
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
        if (inCode) appendCodeBlockCard(parent, codeLang, buf.toString());
        else appendProseView(parent, buf.toString());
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
        body.setPadding(0, dp(3), 0, dp(4));
        parent.addView(body, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));
    }

    private void appendCodeBlockCard(LinearLayout parent, String lang, String code) {
        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setLayoutDirection(View.LAYOUT_DIRECTION_LTR);
        card.setBackground(roundedBg(cCodeBg, cBorder, 12));

        LinearLayout head = new LinearLayout(this);
        head.setGravity(Gravity.CENTER_VERTICAL);
        head.setBackground(roundedBg(cCodeHeader, Color.TRANSPARENT, 11));
        head.setPadding(dp(12), dp(6), dp(10), dp(6));
        TextView langTv = new TextView(this);
        langTv.setText(lang);
        langTv.setTextColor(cTextMuted);
        langTv.setTypeface(Typeface.MONOSPACE);
        langTv.setTextSize(11f);
        head.addView(langTv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        TextView copyBtn = new TextView(this);
        copyBtn.setText("Copy");
        copyBtn.setTextColor(cTextSecondary);
        copyBtn.setTextSize(10.5f);
        copyBtn.setPadding(dp(8), dp(2), dp(8), dp(2));
        copyBtn.setBackground(rippleRoundedBg(Color.TRANSPARENT, cBorderStrong, 6));
        copyBtn.setOnClickListener(v -> {
            copyToClipboard(code);
            copyBtn.setText("Copied");
            copyBtn.postDelayed(() -> copyBtn.setText("Copy"), 1200);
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
        codeTv.setPadding(dp(12), dp(9), dp(12), dp(10));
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
            root.setPadding(dp(14), dp(8), dp(14), dp(8));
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
                bubble.setTextSize(14.3f);
                bubble.setTextDirection(rtl ? View.TEXT_DIRECTION_RTL : View.TEXT_DIRECTION_LTR);
                bubble.setBackground(userBubbleBg());
                bubble.setPadding(dp(15), dp(10), dp(15), dp(10));
                holder.root.addView(bubble, new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
                ));
            } else if (m.optBoolean("__thinking", false)) {
                // Live Animated Thinking Card
                holder.root.setGravity(Gravity.START);
                LinearLayout thinkCard = new LinearLayout(MainActivity.this);
                thinkCard.setOrientation(LinearLayout.HORIZONTAL);
                thinkCard.setGravity(Gravity.CENTER_VERTICAL);
                thinkCard.setBackground(roundedBg(cCard, cBorder, 14));
                thinkCard.setPadding(dp(12), dp(10), dp(14), dp(10));

                ImageView pulseLogo = new ImageView(MainActivity.this);
                pulseLogo.setImageResource(R.drawable.ic_mono_logo);
                pulseLogo.setColorFilter(cTextPrimary, PorterDuff.Mode.SRC_IN);
                LinearLayout.LayoutParams plp = new LinearLayout.LayoutParams(dp(20), dp(20));
                plp.setMarginEnd(dp(8));
                thinkCard.addView(pulseLogo, plp);

                ObjectAnimator pulseAnim = ObjectAnimator.ofFloat(pulseLogo, "alpha", 0.35f, 1.0f);
                pulseAnim.setDuration(750);
                pulseAnim.setRepeatMode(ValueAnimator.REVERSE);
                pulseAnim.setRepeatCount(ValueAnimator.INFINITE);
                pulseAnim.start();

                ThinkingDotsView dots = new ThinkingDotsView(MainActivity.this);
                dots.setDotColor(cTextPrimary);
                LinearLayout.LayoutParams dlp = new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
                );
                dlp.setMarginEnd(dp(8));
                thinkCard.addView(dots, dlp);

                TextView tLbl = new TextView(MainActivity.this);
                tLbl.setText(content.isEmpty() ? t("Thinking...", "در حال تفکر...") : content);
                tLbl.setTextColor(cTextSecondary);
                tLbl.setTextSize(12.8f);
                thinkCard.addView(tLbl);

                holder.root.addView(thinkCard, new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
                ));
            } else {
                // Open monochrome assistant message directly on #050506 canvas (matching monoai.html!)
                holder.root.setGravity(Gravity.START);

                LinearLayout head = new LinearLayout(MainActivity.this);
                head.setGravity(Gravity.CENTER_VERTICAL);
                head.setPadding(0, 0, 0, dp(4));

                TextView brand = new TextView(MainActivity.this);
                brand.setText("MonoAI");
                brand.setTextColor(cTextPrimary);
                brand.setTextSize(14f);
                brand.setTypeface(Typeface.SERIF, Typeface.BOLD);
                head.addView(brand);

                TextView modeBadge = new TextView(MainActivity.this);
                modeBadge.setText(m.optString("mode", "agent").toUpperCase(Locale.US));
                modeBadge.setTextColor(cTextMuted);
                modeBadge.setTypeface(Typeface.MONOSPACE);
                modeBadge.setTextSize(9.5f);
                modeBadge.setPadding(dp(6), dp(1), dp(6), dp(1));
                modeBadge.setBackground(roundedBg(cSubtle, cBorder, 5));
                LinearLayout.LayoutParams mbLp = new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
                );
                mbLp.setMarginStart(dp(7));
                head.addView(modeBadge, mbLp);

                head.addView(new View(MainActivity.this), new LinearLayout.LayoutParams(0, 1, 1f));

                TextView copyTv = new TextView(MainActivity.this);
                copyTv.setText("Copy");
                copyTv.setTextColor(cTextMuted);
                copyTv.setTextSize(11.5f);
                copyTv.setPadding(dp(8), dp(2), dp(8), dp(2));
                copyTv.setOnClickListener(v -> copyToClipboard(content));
                head.addView(copyTv);

                TextView saveTv = new TextView(MainActivity.this);
                saveTv.setText("Save");
                saveTv.setTextColor(cTextMuted);
                saveTv.setTextSize(11.5f);
                saveTv.setPadding(dp(6), dp(2), dp(2), dp(2));
                saveTv.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "save_library");
                        r.put("title", "");
                        r.put("content", content);
                        callRustAsync(r.toString(), res -> toast(t("Saved to Library", "در کتابخانه ذخیره شد")));
                    } catch (Exception ignored) {}
                });
                head.addView(saveTv);
                holder.root.addView(head);

                String thought = m.optString("thought", "");
                if (!thought.trim().isEmpty()) {
                    boolean thRtl = isPersianText(thought);
                    TextView th = new TextView(MainActivity.this);
                    th.setText(t("Reasoning & Plan:\n", "تحلیل و نقشه:\n") + thought);
                    th.setTextColor(cTextSecondary);
                    th.setTextSize(12f);
                    th.setTextDirection(thRtl ? View.TEXT_DIRECTION_RTL : View.TEXT_DIRECTION_LTR);
                    th.setBackground(roundedBg(cElevated, cBorder, 12));
                    th.setPadding(dp(11), dp(8), dp(11), dp(8));
                    LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(
                            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                    );
                    tlp.setMargins(0, dp(3), 0, dp(6));
                    holder.root.addView(th, tlp);
                }

                JSONArray tools = m.optJSONArray("tool_runs");
                if (tools != null) {
                    for (int tIdx = 0; tIdx < tools.length(); tIdx++) {
                        JSONObject tr = tools.optJSONObject(tIdx);
                        if (tr == null) continue;
                        String st = tr.optString("status", "ok");
                        int stroke = "ok".equals(st) ? Color.parseColor("#244E34") : Color.parseColor("#6C2A2A");
                        TextView tc = new TextView(MainActivity.this);
                        StringBuilder sb = new StringBuilder();
                        sb.append("[").append(tr.optString("name").toUpperCase(Locale.US)).append("] ")
                          .append(tr.optString("target")).append(" — ").append(tr.optString("status_label"));
                        String diff = tr.optString("diff", "");
                        if (!diff.isEmpty()) sb.append("\n").append(diff);
                        tc.setText(sb.toString());
                        tc.setTextColor("ok".equals(st) ? cOk : cErr);
                        tc.setTypeface(Typeface.MONOSPACE);
                        tc.setTextDirection(View.TEXT_DIRECTION_LTR);
                        tc.setTextSize(11f);
                        tc.setBackground(roundedBg(cElevated, stroke, 10));
                        tc.setPadding(dp(10), dp(7), dp(10), dp(7));
                        LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                        );
                        clp.setMargins(0, dp(3), 0, dp(5));
                        holder.root.addView(tc, clp);
                    }
                }

                LinearLayout mdWrap = new LinearLayout(MainActivity.this);
                mdWrap.setOrientation(LinearLayout.VERTICAL);
                long msgTs = m.optLong("ts", 0L);
                if (msgTs != 0L && msgTs == typingMsgTs && typingShownChars < content.length()) {
                    String partial = content.substring(0, Math.min(content.length(), typingShownChars));
                    boolean pRtl = isPersianText(partial);
                    TextView typingTv = new TextView(MainActivity.this);
                    typingTv.setText(partial + " ▍");
                    typingTv.setTextColor(cTextPrimary);
                    typingTv.setTextSize(14.3f);
                    typingTv.setLineSpacing(dp(3), 1f);
                    typingTv.setTextDirection(pRtl ? View.TEXT_DIRECTION_RTL : View.TEXT_DIRECTION_LTR);
                    typingTv.setGravity(pRtl ? Gravity.RIGHT : Gravity.LEFT);
                    typingTv.setPadding(0, dp(3), 0, dp(4));
                    typingTv.setOnClickListener(v -> {
                        stopTypingAnimation();
                        notifyItemChanged(position);
                    });
                    mdWrap.addView(typingTv, new LinearLayout.LayoutParams(
                            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                    ));
                } else {
                    appendRenderedMarkdown(mdWrap, content);
                }
                holder.root.addView(mdWrap, new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                ));

                String cpId = m.isNull("checkpoint_id") ? "" : m.optString("checkpoint_id", "");
                if (!cpId.isEmpty()) {
                    Button cpBtn = makeSecondaryButton(t("↺ Restore Checkpoint", "↺ بازگشت به چک‌پوینت"));
                    cpBtn.setOnClickListener(v -> {
                        try {
                            JSONObject r = new JSONObject();
                            r.put("action", "restore_checkpoint");
                            r.put("checkpointId", cpId);
                            callRustAsync(r.toString(), res -> toast("Checkpoint restored"));
                        } catch (Exception ignored) {}
                    });
                    LinearLayout.LayoutParams cplp = new LinearLayout.LayoutParams(
                            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
                    );
                    cplp.setMargins(0, dp(6), 0, 0);
                    holder.root.addView(cpBtn, cplp);
                }
            }

            if (position > lastAnimatedPos) {
                lastAnimatedPos = position;
                holder.root.setAlpha(0f);
                holder.root.setTranslationY(dp(14));
                holder.root.animate().alpha(1f).translationY(0f).setDuration(250)
                        .setInterpolator(silkyEase).start();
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
