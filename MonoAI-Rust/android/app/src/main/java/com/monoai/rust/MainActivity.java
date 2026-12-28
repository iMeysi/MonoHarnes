package com.monoai.rust;

import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.graphics.Color;
import android.graphics.PorterDuff;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.text.Editable;
import android.text.InputType;
import android.text.TextWatcher;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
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
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

public class MainActivity extends AppCompatActivity {

    private static final int TAB_HOME = 0;
    private static final int TAB_PROJECTS = 1;
    private static final int TAB_FILES = 2;
    private static final int TAB_SETTINGS = 3;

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

    // Active Dynamic Palette (Cream Minimal default, switchable to Obsidian Dark)
    private boolean darkMode = false;
    private int cCanvas;
    private int cCard;
    private int cSubtle;
    private int cBorder;
    private int cBorderStrong;
    private int cTextPrimary;
    private int cTextSecondary;
    private int cTextMuted;
    private int cIndigo = Color.parseColor("#4F67FF");
    private int cObsidian = Color.parseColor("#121620");
    private int cUserBubble;
    private int cUserBubbleText;
    private int cOk;
    private int cErr;
    private int cWarn;

    private final ExecutorService executor = Executors.newSingleThreadExecutor();
    private JSONObject appState = new JSONObject();
    private boolean isBusy = false;
    private int activeTab = TAB_HOME;

    // Root views
    private DrawerLayout drawerLayout;
    private LinearLayout mainContainer;
    private LinearLayout topBar;
    private ImageView topLogoView;
    private TextView topBrandText;
    private TextView topThemeBtn;
    private TextView topNewChatBtn;
    private TextView statusBarText;
    private FrameLayout tabHost;
    private LinearLayout bottomNavBar;
    private final TextView[] navTabViews = new TextView[4];

    // Drawer views
    private ScrollView drawerScroll;
    private TextView drawerBrand;
    private LinearLayout drawerProjectsBox;
    private LinearLayout drawerChatsBox;

    // Home Tab views
    private LinearLayout homeTabView;
    private ScrollView homeDashboardScroll;
    private LinearLayout homeDashboardContent;
    private RecyclerView chatRecycler;
    private ChatAdapter chatAdapter;
    private LinearLayout composerWrap;
    private LinearLayout composerBox;
    private EditText composerInput;
    private TextView modeChip;
    private TextView diffChip;
    private Button sendButton;

    // Projects, Files, Settings Tab containers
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
        applyThemeToStaticChrome();
        initRustCore();
    }

    @Override
    protected void onDestroy() {
        executor.shutdownNow();
        super.onDestroy();
    }

    private void applyPaletteValues(boolean dark) {
        this.darkMode = dark;
        if (!dark) {
            // Minimal Cream & Obsidian Palette (#F1F3F7, #FFFFFF, #121620, #4F67FF, #9299A6)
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
            // Obsidian Dark Companion Palette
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

    private View buildRootLayout() {
        drawerLayout = new DrawerLayout(this);
        drawerLayout.setFitsSystemWindows(true);

        mainContainer = new LinearLayout(this);
        mainContainer.setOrientation(LinearLayout.VERTICAL);
        drawerLayout.addView(mainContainer, new DrawerLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        // 1. TOP HEADER BAR (Minimal Logo + monoai wordmark + Theme & New Chat circles)
        topBar = new LinearLayout(this);
        topBar.setOrientation(LinearLayout.HORIZONTAL);
        topBar.setGravity(Gravity.CENTER_VERTICAL);
        topBar.setPadding(dp(16), dp(10), dp(16), dp(10));

        LinearLayout brandClick = new LinearLayout(this);
        brandClick.setOrientation(LinearLayout.HORIZONTAL);
        brandClick.setGravity(Gravity.CENTER_VERTICAL);
        brandClick.setOnClickListener(v -> drawerLayout.openDrawer(GravityCompat.START));

        topLogoView = new ImageView(this);
        topLogoView.setImageResource(R.drawable.ic_mono_logo);
        LinearLayout.LayoutParams logoLp = new LinearLayout.LayoutParams(dp(26), dp(26));
        logoLp.setMargins(0, 0, dp(8), 0);
        brandClick.addView(topLogoView, logoLp);

        topBrandText = new TextView(this);
        topBrandText.setText("monoai");
        topBrandText.setTextSize(19.5f);
        topBrandText.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        brandClick.addView(topBrandText);

        topBar.addView(brandClick, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        topThemeBtn = new TextView(this);
        topThemeBtn.setText("◐");
        topThemeBtn.setTextSize(15f);
        topThemeBtn.setGravity(Gravity.CENTER);
        topThemeBtn.setOnClickListener(v -> toggleTheme());
        LinearLayout.LayoutParams thLp = new LinearLayout.LayoutParams(dp(34), dp(34));
        thLp.setMargins(0, 0, dp(8), 0);
        topBar.addView(topThemeBtn, thLp);

        topNewChatBtn = new TextView(this);
        topNewChatBtn.setText("+");
        topNewChatBtn.setTextSize(18f);
        topNewChatBtn.setTypeface(Typeface.DEFAULT_BOLD);
        topNewChatBtn.setGravity(Gravity.CENTER);
        topNewChatBtn.setOnClickListener(v -> {
            callRustAsync("{\"action\":\"new_chat\",\"exitProject\":false}", null);
            switchTab(TAB_HOME);
        });
        topBar.addView(topNewChatBtn, new LinearLayout.LayoutParams(dp(34), dp(34)));

        mainContainer.addView(topBar, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        // Busy Status Banner
        statusBarText = new TextView(this);
        statusBarText.setVisibility(View.GONE);
        statusBarText.setTextSize(12f);
        statusBarText.setPadding(dp(16), dp(6), dp(16), dp(6));
        mainContainer.addView(statusBarText);

        // 2. TAB HOST
        tabHost = new FrameLayout(this);
        mainContainer.addView(tabHost, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        ));

        // TAB 0: HOME (Dashboard + Chat + Floating Composer)
        homeTabView = new LinearLayout(this);
        homeTabView.setOrientation(LinearLayout.VERTICAL);

        homeDashboardScroll = new ScrollView(this);
        homeDashboardContent = new LinearLayout(this);
        homeDashboardContent.setOrientation(LinearLayout.VERTICAL);
        homeDashboardContent.setPadding(dp(16), dp(6), dp(16), dp(14));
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

        // Floating Pill Composer
        composerWrap = new LinearLayout(this);
        composerWrap.setOrientation(LinearLayout.VERTICAL);
        composerWrap.setPadding(dp(14), dp(6), dp(14), dp(10));

        composerBox = new LinearLayout(this);
        composerBox.setOrientation(LinearLayout.VERTICAL);
        composerBox.setPadding(dp(14), dp(10), dp(12), dp(10));

        composerInput = new EditText(this);
        composerInput.setHint("Ask monoai anything, or /plan, /review, /fix...");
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
        composerRow.setPadding(0, dp(6), 0, 0);

        modeChip = new TextView(this);
        modeChip.setText("Agent ▾");
        modeChip.setTextSize(12f);
        modeChip.setPadding(dp(11), dp(5), dp(11), dp(5));
        modeChip.setOnClickListener(v -> cycleHarnessMode());
        composerRow.addView(modeChip);

        diffChip = new TextView(this);
        diffChip.setText("Diff");
        diffChip.setTextSize(12f);
        diffChip.setPadding(dp(11), dp(5), dp(11), dp(5));
        diffChip.setOnClickListener(v -> openDiffDialog());
        LinearLayout.LayoutParams dLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        dLp.setMargins(dp(6), 0, 0, 0);
        composerRow.addView(diffChip, dLp);

        composerRow.addView(new View(this), new LinearLayout.LayoutParams(0, 1, 1f));

        sendButton = new Button(this);
        sendButton.setText("Send");
        sendButton.setAllCaps(false);
        sendButton.setTextColor(Color.WHITE);
        sendButton.setTextSize(12.8f);
        sendButton.setTypeface(Typeface.DEFAULT_BOLD);
        sendButton.setPadding(dp(16), dp(6), dp(16), dp(6));
        sendButton.setMinHeight(0);
        sendButton.setMinimumHeight(0);
        sendButton.setOnClickListener(v -> sendCurrentPrompt());
        composerRow.addView(sendButton);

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

        // 3. CLEAN 4-TAB BOTTOM NAVIGATION BAR (Home | Projects | Files | Settings)
        bottomNavBar = new LinearLayout(this);
        bottomNavBar.setOrientation(LinearLayout.HORIZONTAL);
        bottomNavBar.setPadding(dp(8), dp(8), dp(8), dp(10));
        String[] navLabels = {"⌂\nHome", "◫\nProjects", "⌘\nFiles", "⚙\nSettings"};
        for (int i = 0; i < 4; i++) {
            final int tabIdx = i;
            TextView tv = new TextView(this);
            tv.setText(navLabels[i]);
            tv.setTextSize(11.5f);
            tv.setGravity(Gravity.CENTER);
            tv.setPadding(dp(4), dp(4), dp(4), dp(4));
            tv.setOnClickListener(v -> switchTab(tabIdx));
            navTabViews[i] = tv;
            bottomNavBar.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        }
        mainContainer.addView(bottomNavBar, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        // 4. LEFT SIDEBAR DRAWER (Quick Chat & Project Switcher)
        drawerScroll = new ScrollView(this);
        DrawerLayout.LayoutParams dlp = new DrawerLayout.LayoutParams(dp(292), ViewGroup.LayoutParams.MATCH_PARENT);
        dlp.gravity = GravityCompat.START;
        drawerLayout.addView(drawerScroll, dlp);

        LinearLayout drawerContent = new LinearLayout(this);
        drawerContent.setOrientation(LinearLayout.VERTICAL);
        drawerContent.setPadding(dp(16), dp(18), dp(16), dp(22));
        drawerScroll.addView(drawerContent);

        drawerBrand = new TextView(this);
        drawerBrand.setText("monoai");
        drawerBrand.setTextSize(20f);
        drawerBrand.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        drawerContent.addView(drawerBrand);

        drawerProjectsBox = new LinearLayout(this);
        drawerProjectsBox.setOrientation(LinearLayout.VERTICAL);
        drawerProjectsBox.setPadding(0, dp(14), 0, dp(12));
        drawerContent.addView(drawerProjectsBox);

        drawerChatsBox = new LinearLayout(this);
        drawerChatsBox.setOrientation(LinearLayout.VERTICAL);
        drawerContent.addView(drawerChatsBox);

        return drawerLayout;
    }

    private void applyThemeToStaticChrome() {
        drawerLayout.setBackgroundColor(cCanvas);
        mainContainer.setBackgroundColor(cCanvas);
        topBar.setBackgroundColor(cCanvas);
        topLogoView.setColorFilter(cTextPrimary, PorterDuff.Mode.SRC_IN);
        topBrandText.setTextColor(cTextPrimary);

        topThemeBtn.setTextColor(cTextPrimary);
        topThemeBtn.setBackground(roundedBg(cCard, cBorder, 17));
        topNewChatBtn.setTextColor(Color.WHITE);
        topNewChatBtn.setBackground(roundedBg(cObsidian, Color.TRANSPARENT, 17));

        statusBarText.setBackgroundColor(cSubtle);
        statusBarText.setTextColor(cIndigo);

        chatRecycler.setBackgroundColor(cCanvas);
        composerWrap.setBackgroundColor(cCanvas);
        composerBox.setBackground(roundedBg(cCard, cBorderStrong, 20));
        composerInput.setTextColor(cTextPrimary);
        composerInput.setHintTextColor(cTextMuted);

        modeChip.setTextColor(cIndigo);
        modeChip.setBackground(roundedBg(cSubtle, cBorder, 12));
        diffChip.setTextColor(cTextSecondary);
        diffChip.setBackground(roundedBg(cSubtle, cBorder, 12));
        sendButton.setBackground(roundedBg(cIndigo, Color.TRANSPARENT, 12));

        bottomNavBar.setBackground(roundedBg(cCard, cBorder, 0));
        drawerScroll.setBackgroundColor(cCard);
        drawerBrand.setTextColor(cTextPrimary);

        for (int i = 0; i < 4; i++) {
            boolean active = (i == activeTab);
            navTabViews[i].setTextColor(active ? cIndigo : cTextMuted);
            navTabViews[i].setTypeface(Typeface.DEFAULT, active ? Typeface.BOLD : Typeface.NORMAL);
        }
    }

    private void switchTab(int tabIdx) {
        activeTab = tabIdx;
        homeTabView.setVisibility(tabIdx == TAB_HOME ? View.VISIBLE : View.GONE);
        projectsTabScroll.setVisibility(tabIdx == TAB_PROJECTS ? View.VISIBLE : View.GONE);
        filesTabScroll.setVisibility(tabIdx == TAB_FILES ? View.VISIBLE : View.GONE);
        settingsTabScroll.setVisibility(tabIdx == TAB_SETTINGS ? View.VISIBLE : View.GONE);
        applyThemeToStaticChrome();
        if (tabIdx == TAB_PROJECTS) renderProjectsTab();
        else if (tabIdx == TAB_FILES) renderFilesTab();
        else if (tabIdx == TAB_SETTINGS) renderSettingsTab();
    }

    private void toggleTheme() {
        boolean next = !darkMode;
        applyPaletteValues(next);
        applyThemeToStaticChrome();
        refreshAllUI();
        try {
            JSONObject r = new JSONObject();
            r.put("action", "save_settings");
            r.put("darkMode", next);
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
                                if (savedDark != darkMode) {
                                    applyPaletteValues(savedDark);
                                    applyThemeToStaticChrome();
                                }
                            }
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
        renderDrawer();
        renderHomeTab();
        if (activeTab == TAB_PROJECTS) renderProjectsTab();
        else if (activeTab == TAB_FILES) renderFilesTab();
        else if (activeTab == TAB_SETTINGS) renderSettingsTab();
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
        String mode = settings != null ? capitalize(settings.optString("harness_mode", "agent")) : "Agent";

        JSONObject scope = getActiveScopeJson();
        JSONObject files = scope != null ? scope.optJSONObject("files") : null;
        int fileCount = files != null ? files.length() : 0;
        String activeProjId = appState.isNull("active_project_id") ? "" : appState.optString("active_project_id", "");
        String scopeTitle = !activeProjId.isEmpty() && scope != null
                ? scope.optString("name", "Project")
                : "Good day, monoai.";

        // Greeting Title & Subtitle (Exact Aura dashboard rhythm)
        TextView greet = new TextView(this);
        greet.setText(scopeTitle);
        greet.setTextColor(cTextPrimary);
        greet.setTextSize(24f);
        greet.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        homeDashboardContent.addView(greet);

        TextView sub = new TextView(this);
        sub.setText(provName + "  ·  " + fileCount + " files  ·  Rust Core ready");
        sub.setTextColor(cTextMuted);
        sub.setTextSize(13f);
        sub.setPadding(0, dp(3), 0, dp(16));
        homeDashboardContent.addView(sub);

        // Card 1: Current Ambience / Workspace Readiness Card
        LinearLayout heroCard = makeCardContainer();
        TextView cardHead = new TextView(this);
        cardHead.setText("Current Workspace");
        cardHead.setTextColor(cTextPrimary);
        cardHead.setTextSize(14.5f);
        cardHead.setTypeface(Typeface.DEFAULT_BOLD);
        heroCard.addView(cardHead);

        // Centered Logo Ring Badge
        LinearLayout centerBox = new LinearLayout(this);
        centerBox.setOrientation(LinearLayout.VERTICAL);
        centerBox.setGravity(Gravity.CENTER);
        centerBox.setPadding(0, dp(14), 0, dp(14));

        FrameLayout ring = new FrameLayout(this);
        ring.setBackground(roundedBg(cSubtle, cIndigo, 48));
        ImageView bigLogo = new ImageView(this);
        bigLogo.setImageResource(R.drawable.ic_mono_logo);
        bigLogo.setColorFilter(cTextPrimary, PorterDuff.Mode.SRC_IN);
        FrameLayout.LayoutParams blp = new FrameLayout.LayoutParams(dp(44), dp(44));
        blp.gravity = Gravity.CENTER;
        ring.addView(bigLogo, blp);
        centerBox.addView(ring, new LinearLayout.LayoutParams(dp(86), dp(86)));

        TextView flowLbl = new TextView(this);
        flowLbl.setText(mode + " Flow  ·  Zero CORS");
        flowLbl.setTextColor(cTextSecondary);
        flowLbl.setTextSize(12.5f);
        flowLbl.setPadding(0, dp(8), 0, 0);
        centerBox.addView(flowLbl);
        heroCard.addView(centerBox);

        // Quick Action Pills Row
        LinearLayout pillRow = new LinearLayout(this);
        pillRow.setOrientation(LinearLayout.HORIZONTAL);
        pillRow.setGravity(Gravity.CENTER);
        String[][] pills = {
                {"/plan", "/plan Analyze workspace and design architecture"},
                {"/review", "/review Audit workspace files for bugs"},
                {"/fix", "/fix Check and fix workspace code"},
                {"/init", "/init"}
        };
        for (String[] p : pills) {
            TextView chip = new TextView(this);
            chip.setText(p[0]);
            chip.setTextColor(cTextPrimary);
            chip.setTextSize(12f);
            chip.setPadding(dp(12), dp(6), dp(12), dp(6));
            chip.setBackground(roundedBg(cSubtle, cBorder, 16));
            chip.setOnClickListener(v -> {
                composerInput.setText(p[1]);
                sendCurrentPrompt();
            });
            LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
            );
            clp.setMargins(dp(3), 0, dp(3), 0);
            pillRow.addView(chip, clp);
        }
        heroCard.addView(pillRow);
        homeDashboardContent.addView(heroCard);

        // Card 2: Smart Spaces (Projects Quick Grid)
        TextView spTitle = new TextView(this);
        spTitle.setText("Smart Spaces (Projects)");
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
                tile.setBackground(roundedBg(cCard, isActive ? cIndigo : cBorder, 16));
                tile.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_project");
                        r.put("projectId", pid);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                });

                TextView tName = new TextView(this);
                tName.setText(p.optString("name", "Project"));
                tName.setTextColor(cTextPrimary);
                tName.setTextSize(13.5f);
                tName.setTypeface(Typeface.DEFAULT_BOLD);
                tName.setSingleLine(true);
                tile.addView(tName);

                JSONObject pf = p.optJSONObject("files");
                int fc = pf != null ? pf.length() : 0;
                TextView tSub = new TextView(this);
                tSub.setText((isActive ? "● Active · " : "○ ") + fc + " files");
                tSub.setTextColor(isActive ? cIndigo : cTextMuted);
                tSub.setTextSize(11.5f);
                tSub.setPadding(0, dp(4), 0, 0);
                tile.addView(tSub);

                LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
                tlp.setMargins(i == 0 ? 0 : dp(5), 0, i == 0 ? dp(5) : 0, 0);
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
        h.setText("Projects & Chats");
        h.setTextColor(cTextPrimary);
        h.setTextSize(22f);
        h.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        header.addView(h, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        Button addP = makeAccentButton("+ New Project");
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
                if (active) card.setBackground(roundedBg(cCard, cIndigo, 16));
                LinearLayout top = new LinearLayout(this);
                top.setGravity(Gravity.CENTER_VERTICAL);

                TextView title = new TextView(this);
                title.setText((p.optBoolean("starred") ? "★ " : "") + pname);
                title.setTextColor(cTextPrimary);
                title.setTextSize(15f);
                title.setTypeface(Typeface.DEFAULT_BOLD);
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

                TextView editBtn = new TextView(this);
                editBtn.setText("Edit");
                editBtn.setTextColor(cIndigo);
                editBtn.setTextSize(12f);
                editBtn.setPadding(dp(8), dp(4), dp(8), dp(4));
                editBtn.setOnClickListener(v -> openProjectDialog(p));
                top.addView(editBtn);

                TextView delBtn = new TextView(this);
                delBtn.setText("✕");
                delBtn.setTextColor(cErr);
                delBtn.setPadding(dp(8), dp(4), dp(4), dp(4));
                delBtn.setOnClickListener(v -> confirmDeleteProject(pid, pname));
                top.addView(delBtn);

                card.addView(top);

                TextView desc = new TextView(this);
                desc.setText(p.optString("desc", "Isolated workspace with MONO.md and checkpoints."));
                desc.setTextColor(cTextSecondary);
                desc.setTextSize(12.5f);
                desc.setPadding(0, dp(4), 0, 0);
                card.addView(desc);

                LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                );
                clp.setMargins(0, dp(10), 0, 0);
                projectsTabContent.addView(card, clp);
            }
        }

        // Chats list card
        TextView chHead = new TextView(this);
        chHead.setText("All Chats");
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
                row.setPadding(0, dp(8), 0, dp(8));

                TextView tv = new TextView(this);
                tv.setText(ctitle);
                tv.setTextColor(cTextPrimary);
                tv.setTextSize(13.8f);
                tv.setSingleLine(true);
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

                TextView ren = new TextView(this);
                ren.setText("✎");
                ren.setTextColor(cTextMuted);
                ren.setPadding(dp(8), dp(2), dp(8), dp(2));
                ren.setOnClickListener(v -> openRenameChatDialog(cid, ctitle));
                row.addView(ren);

                TextView del = new TextView(this);
                del.setText("✕");
                del.setTextColor(cErr);
                del.setPadding(dp(6), dp(2), dp(4), dp(2));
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
            empty.setText("No saved chats yet. Start a conversation on Home.");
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
        h.setText("Workspace & MONO.md");
        h.setTextColor(cTextPrimary);
        h.setTextSize(22f);
        h.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        header.addView(h, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        Button newF = makeAccentButton("+ File");
        newF.setOnClickListener(v -> openFileEditorDialog("module.rs", ""));
        header.addView(newF);
        filesTabContent.addView(header);

        // MONO.md Card
        LinearLayout monoCard = makeCardContainer();
        TextView mlbl = new TextView(this);
        mlbl.setText("MONO.md (Project Rules)");
        mlbl.setTextColor(cTextPrimary);
        mlbl.setTextSize(14f);
        mlbl.setTypeface(Typeface.DEFAULT_BOLD);
        monoCard.addView(mlbl);

        EditText instrEd = makeInput(scope != null ? scope.optString("instructions", "") : "", "Define project coding rules...");
        instrEd.setSingleLine(false);
        instrEd.setMinLines(3);
        monoCard.addView(instrEd);

        Button saveMono = makeAccentButton("Save MONO.md");
        saveMono.setOnClickListener(v -> {
            try {
                JSONObject r = new JSONObject();
                r.put("action", "update_knowledge");
                r.put("instructions", instrEd.getText().toString());
                r.put("notes", scope != null ? scope.optString("notes", "") : "");
                callRustAsync(r.toString(), null);
                toast("MONO.md saved");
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
        flbl.setText("Files (" + files.length() + ")");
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
            row.setPadding(dp(10), dp(9), dp(10), dp(9));
            row.setBackground(roundedBg(cSubtle, cBorder, 12));

            TextView tv = new TextView(this);
            tv.setText(fname);
            tv.setTextColor(cTextPrimary);
            tv.setTypeface(Typeface.MONOSPACE);
            tv.setTextSize(12.5f);
            tv.setOnClickListener(v -> openFileEditorDialog(fname, fbody));
            row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

            TextView del = new TextView(this);
            del.setText("✕");
            del.setTextColor(cErr);
            del.setPadding(dp(8), dp(2), dp(4), dp(2));
            del.setOnClickListener(v -> {
                try {
                    JSONObject r = new JSONObject();
                    r.put("action", "delete_file");
                    r.put("path", fname);
                    callRustAsync(r.toString(), null);
                    toast("Deleted " + fname);
                } catch (Exception ignored) {}
            });
            row.addView(del);

            LinearLayout.LayoutParams rlp = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
            );
            rlp.setMargins(0, dp(5), 0, 0);
            filesCard.addView(row, rlp);
        }
        filesTabContent.addView(filesCard);

        // Diff & Checkpoint Card
        LinearLayout diffCard = makeCardContainer();
        LinearLayout diffRow = new LinearLayout(this);
        diffRow.setGravity(Gravity.CENTER_VERTICAL);
        TextView dl = new TextView(this);
        dl.setText("Checkpoints & Diff");
        dl.setTextColor(cTextPrimary);
        dl.setTextSize(14f);
        dl.setTypeface(Typeface.DEFAULT_BOLD);
        diffRow.addView(dl, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        Button viewD = makeAccentButton("View Diff");
        viewD.setOnClickListener(v -> openDiffDialog());
        diffRow.addView(viewD);
        diffCard.addView(diffRow);

        LinearLayout.LayoutParams dLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        dLp.setMargins(0, dp(12), 0, 0);
        filesTabContent.addView(diffCard, dLp);
    }

    private void renderSettingsTab() {
        settingsTabContent.removeAllViews();
        JSONObject s = appState.optJSONObject("settings");
        if (s == null) s = new JSONObject();

        TextView h = new TextView(this);
        h.setText("Settings");
        h.setTextColor(cTextPrimary);
        h.setTextSize(22f);
        h.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        h.setPadding(0, 0, 0, dp(12));
        settingsTabContent.addView(h);

        // Appearance Card
        LinearLayout themeCard = makeCardContainer();
        LinearLayout tRow = new LinearLayout(this);
        tRow.setGravity(Gravity.CENTER_VERTICAL);
        TextView tLbl = new TextView(this);
        tLbl.setText(darkMode ? "Theme: Obsidian Dark" : "Theme: Cream Minimal");
        tLbl.setTextColor(cTextPrimary);
        tLbl.setTextSize(14f);
        tLbl.setTypeface(Typeface.DEFAULT_BOLD);
        tRow.addView(tLbl, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        Button switchTh = makeAccentButton(darkMode ? "Switch to Cream" : "Switch to Dark");
        switchTh.setOnClickListener(v -> toggleTheme());
        tRow.addView(switchTh);
        themeCard.addView(tRow);
        settingsTabContent.addView(themeCard);

        // Provider & API Card
        LinearLayout apiCard = makeCardContainer();
        LinearLayout.LayoutParams aLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        aLp.setMargins(0, dp(12), 0, 0);

        apiCard.addView(makeFieldLabel("Provider (Native Rust TLS — Zero CORS)"));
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

        apiCard.addView(makeFieldLabel("API Key (auto-detects nvapi-, AIza, sk-or-, gsk_)"));
        EditText keyInput = makeInput(s.optString("api_key", ""), "Paste API key...");
        keyInput.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD);
        apiCard.addView(keyInput);

        apiCard.addView(makeFieldLabel("Base URL"));
        EditText urlInput = makeInput(s.optString("base_url", PROVIDER_URLS[selIdx]), "https://...");
        apiCard.addView(urlInput);

        apiCard.addView(makeFieldLabel("Backend Model ID (optional)"));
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

        Button testBtn = makeSecondaryButton("Test & Fetch Models");
        testBtn.setOnClickListener(v -> {
            testStatus.setText("Connecting via Rust TLS...");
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
                        testStatus.setText("Connected! Found " + len + " model(s) — tap one:");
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
                                chip.setBackground(roundedBg(cSubtle, cBorder, 10));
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

        Button saveBtn = makeAccentButton("Save Settings");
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
                toast("Settings saved");
            } catch (Exception ignored) {}
        });
        LinearLayout.LayoutParams sLp = new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        sLp.setMargins(dp(8), 0, 0, 0);
        btnRow.addView(saveBtn, sLp);

        apiCard.addView(btnRow);
        apiCard.addView(testStatus);
        apiCard.addView(modelsBox);
        settingsTabContent.addView(apiCard, aLp);
    }

    private void renderDrawer() {
        drawerProjectsBox.removeAllViews();
        drawerChatsBox.removeAllViews();

        TextView pHead = new TextView(this);
        pHead.setText("PROJECTS");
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
                tv.setText((p.optBoolean("starred") ? "★ " : "◫ ") + p.optString("name", "Project"));
                tv.setTextColor(active ? cIndigo : cTextPrimary);
                tv.setTextSize(13.5f);
                tv.setPadding(dp(8), dp(7), dp(8), dp(7));
                tv.setBackground(roundedBg(active ? cSubtle : Color.TRANSPARENT, Color.TRANSPARENT, 10));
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
        cHead.setText("CHATS");
        cHead.setTextColor(cTextMuted);
        cHead.setTextSize(11f);
        cHead.setTypeface(Typeface.DEFAULT_BOLD);
        cHead.setPadding(0, dp(6), 0, dp(4));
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
                row.setPadding(dp(8), dp(6), dp(4), dp(6));
                row.setBackground(roundedBg(active ? cSubtle : Color.TRANSPARENT, Color.TRANSPARENT, 10));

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

                TextView del = new TextView(this);
                del.setText("✕");
                del.setTextColor(cErr);
                del.setPadding(dp(6), dp(2), dp(6), dp(2));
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
        card.setPadding(dp(15), dp(14), dp(15), dp(14));
        return card;
    }

    private Button makeAccentButton(String text) {
        Button b = new Button(this);
        b.setText(text);
        b.setAllCaps(false);
        b.setTextColor(Color.WHITE);
        b.setTextSize(12.5f);
        b.setTypeface(Typeface.DEFAULT_BOLD);
        b.setBackground(roundedBg(cIndigo, Color.TRANSPARENT, 12));
        b.setPadding(dp(14), dp(7), dp(14), dp(7));
        b.setMinHeight(0);
        b.setMinimumHeight(0);
        return b;
    }

    private Button makeSecondaryButton(String text) {
        Button b = new Button(this);
        b.setText(text);
        b.setAllCaps(false);
        b.setTextColor(cTextPrimary);
        b.setTextSize(12.5f);
        b.setBackground(roundedBg(cSubtle, cBorder, 12));
        b.setPadding(dp(14), dp(7), dp(14), dp(7));
        b.setMinHeight(0);
        b.setMinimumHeight(0);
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
        ed.setBackground(roundedBg(cSubtle, cBorder, 11));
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
        sendButton.setEnabled(false);
        statusBarText.setText("monoai Rust Harness working...");
        statusBarText.setVisibility(View.VISIBLE);

        try {
            JSONObject r = new JSONObject();
            r.put("action", "send_message");
            r.put("text", text);
            callRustAsync(r.toString(), resp -> {
                isBusy = false;
                sendButton.setEnabled(true);
                statusBarText.setVisibility(View.GONE);
                if (!resp.optBoolean("ok", false)) {
                    toast("Error: " + resp.optString("error", "Unknown error"));
                }
            });
        } catch (Exception e) {
            isBusy = false;
            sendButton.setEnabled(true);
            statusBarText.setVisibility(View.GONE);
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
        box.addView(pathEd);
        box.addView(bodyEd);

        new AlertDialog.Builder(this)
                .setTitle("Edit File")
                .setView(box)
                .setPositiveButton("Save", (d, w) -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "write_file");
                        r.put("path", pathEd.getText().toString().trim());
                        r.put("content", bodyEd.getText().toString());
                        callRustAsync(r.toString(), null);
                        toast("Saved " + pathEd.getText().toString().trim());
                    } catch (Exception ignored) {}
                })
                .setNegativeButton("Cancel", null)
                .show();
    }

    private void openDiffDialog() {
        callRustAsync("{\"action\":\"get_diff\"}", resp -> {
            String diff = resp.optString("diff", "No diff available.");
            ScrollView sv = new ScrollView(this);
            sv.setBackgroundColor(cCard);
            TextView tv = new TextView(this);
            tv.setText(diff);
            tv.setTypeface(Typeface.MONOSPACE);
            tv.setTextColor(cTextPrimary);
            tv.setTextSize(11.5f);
            tv.setPadding(dp(14), dp(12), dp(14), dp(12));
            sv.addView(tv);

            new AlertDialog.Builder(this)
                    .setTitle("Workspace Diff")
                    .setView(sv)
                    .setNeutralButton("Restore Checkpoint", (d, w) ->
                            callRustAsync("{\"action\":\"restore_checkpoint\",\"checkpointId\":\"\"}", r -> toast("Checkpoint restored")))
                    .setPositiveButton("Close", null)
                    .show();
        });
    }

    private void openProjectDialog(JSONObject existing) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setBackgroundColor(cCard);
        box.setPadding(dp(14), dp(12), dp(14), dp(12));

        EditText nameEd = makeInput(existing != null ? existing.optString("name", "") : "", "Project name");
        EditText descEd = makeInput(existing != null ? existing.optString("desc", "") : "", "Description");
        EditText instrEd = makeInput(existing != null ? existing.optString("instructions", "") : "Keep code modular and clean.", "MONO.md rules");
        instrEd.setSingleLine(false);
        instrEd.setMinLines(3);
        box.addView(nameEd);
        box.addView(descEd);
        box.addView(instrEd);

        new AlertDialog.Builder(this)
                .setTitle(existing != null ? "Edit Project" : "New Project")
                .setView(box)
                .setPositiveButton("Save", (d, w) -> {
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
                .setNegativeButton("Cancel", null)
                .show();
    }

    private void confirmDeleteProject(String pid, String pname) {
        new AlertDialog.Builder(this)
                .setTitle("Delete Project")
                .setMessage("Delete \"" + pname + "\" and its chats?")
                .setPositiveButton("Delete", (d, w) -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "delete_project");
                        r.put("projectId", pid);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                })
                .setNegativeButton("Cancel", null)
                .show();
    }

    private void openRenameChatDialog(String cid, String curTitle) {
        EditText ed = makeInput(curTitle, "Chat title");
        new AlertDialog.Builder(this)
                .setTitle("Rename Chat")
                .setView(ed)
                .setPositiveButton("Rename", (d, w) -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "rename_chat");
                        r.put("chatId", cid);
                        r.put("title", ed.getText().toString().trim());
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                })
                .setNegativeButton("Cancel", null)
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
            toast("Copied");
        }
    }

    private class ChatAdapter extends RecyclerView.Adapter<ChatAdapter.Holder> {
        private List<JSONObject> items = new ArrayList<>();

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
                TextView bubble = new TextView(MainActivity.this);
                bubble.setText(content);
                bubble.setTextColor(cUserBubbleText);
                bubble.setTextSize(14.5f);
                bubble.setTextDirection(View.TEXT_DIRECTION_ANY_RTL);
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
                mlLp.setMargins(0, 0, dp(6), 0);
                head.addView(miniLogo, mlLp);

                TextView brand = new TextView(MainActivity.this);
                brand.setText("monoai  ·  " + capitalize(m.optString("mode", "agent")));
                brand.setTextColor(cTextSecondary);
                brand.setTextSize(12f);
                brand.setTypeface(Typeface.DEFAULT_BOLD);
                head.addView(brand, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                TextView copyBtn = new TextView(MainActivity.this);
                copyBtn.setText("Copy");
                copyBtn.setTextColor(cIndigo);
                copyBtn.setTextSize(11.5f);
                copyBtn.setPadding(dp(8), dp(2), dp(2), dp(2));
                copyBtn.setOnClickListener(v -> copyToClipboard(content));
                head.addView(copyBtn);
                card.addView(head);

                String thought = m.optString("thought", "");
                if (!thought.trim().isEmpty()) {
                    TextView th = new TextView(MainActivity.this);
                    th.setText("Plan / Reasoning:\n" + thought);
                    th.setTextColor(cTextSecondary);
                    th.setTextSize(12f);
                    th.setTextDirection(View.TEXT_DIRECTION_ANY_RTL);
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
                    for (int t = 0; t < tools.length(); t++) {
                        JSONObject tr = tools.optJSONObject(t);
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

                TextView body = new TextView(MainActivity.this);
                body.setText(content);
                body.setTextColor(cTextPrimary);
                body.setTextSize(14.2f);
                body.setTextDirection(View.TEXT_DIRECTION_ANY_RTL);
                body.setTextIsSelectable(true);
                body.setPadding(0, dp(6), 0, dp(2));
                card.addView(body);

                String cpId = m.isNull("checkpoint_id") ? "" : m.optString("checkpoint_id", "");
                if (!cpId.isEmpty()) {
                    Button cpBtn = makeSecondaryButton("↺ Restore Checkpoint");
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
                    cplp.setMargins(0, dp(8), 0, 0);
                    card.addView(cpBtn, cplp);
                }

                holder.root.addView(card, new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                ));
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
