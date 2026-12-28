package com.monoai.rust;

import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.graphics.Color;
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
import android.widget.ArrayAdapter;
import android.widget.Button;
import android.widget.EditText;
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

    private static final int BG_BASE = Color.parseColor("#050506");
    private static final int BG_SIDEBAR = Color.parseColor("#0B0B0E");
    private static final int BG_SURFACE = Color.parseColor("#16161C");
    private static final int BG_USER_BUBBLE = Color.parseColor("#24242C");
    private static final int BG_TOOL_CARD = Color.parseColor("#0C0C10");
    private static final int BORDER_SUBTLE = Color.parseColor("#26262F");
    private static final int BORDER_STRONG = Color.parseColor("#3E3E4C");
    private static final int TEXT_PRIMARY = Color.parseColor("#ECECEF");
    private static final int TEXT_SECONDARY = Color.parseColor("#A1A1AA");
    private static final int TEXT_MUTED = Color.parseColor("#71717A");
    private static final int COLOR_OK = Color.parseColor("#4ADE80");
    private static final int COLOR_ERR = Color.parseColor("#F87171");
    private static final int COLOR_WARN = Color.parseColor("#FBBF24");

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

    private final ExecutorService executor = Executors.newSingleThreadExecutor();
    private JSONObject appState = new JSONObject();
    private boolean isBusy = false;

    private DrawerLayout drawerLayout;
    private LinearLayout projectsListContainer;
    private LinearLayout chatsListContainer;
    private TextView topProviderPill;
    private TextView modeChip;
    private TextView projectBanner;
    private TextView statusBarText;
    private RecyclerView chatRecycler;
    private ChatAdapter chatAdapter;
    private EditText composerInput;
    private Button sendButton;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        getWindow().setStatusBarColor(BG_BASE);
        getWindow().setNavigationBarColor(BG_BASE);
        WindowInsetsControllerCompat insets =
                new WindowInsetsControllerCompat(getWindow(), getWindow().getDecorView());
        insets.setAppearanceLightStatusBars(false);
        insets.setAppearanceLightNavigationBars(false);

        setContentView(buildRootLayout());
        initRustCore();
    }

    @Override
    protected void onDestroy() {
        executor.shutdownNow();
        super.onDestroy();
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
        drawerLayout.setBackgroundColor(BG_BASE);
        drawerLayout.setFitsSystemWindows(true);

        // MAIN CONTENT
        LinearLayout main = new LinearLayout(this);
        main.setOrientation(LinearLayout.VERTICAL);
        main.setBackgroundColor(BG_BASE);
        drawerLayout.addView(main, new DrawerLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT
        ));

        // Top Bar
        LinearLayout topBar = new LinearLayout(this);
        topBar.setOrientation(LinearLayout.HORIZONTAL);
        topBar.setGravity(Gravity.CENTER_VERTICAL);
        topBar.setBackgroundColor(Color.parseColor("#0A0A0D"));
        topBar.setPadding(dp(10), dp(8), dp(10), dp(8));

        Button menuBtn = makePillButton("☰", BG_SURFACE, TEXT_PRIMARY);
        menuBtn.setOnClickListener(v -> drawerLayout.openDrawer(GravityCompat.START));
        topBar.addView(menuBtn);

        topProviderPill = new TextView(this);
        topProviderPill.setText("Mono Core · NVIDIA NIM");
        topProviderPill.setTextColor(TEXT_PRIMARY);
        topProviderPill.setTextSize(12.5f);
        topProviderPill.setGravity(Gravity.CENTER);
        topProviderPill.setPadding(dp(12), dp(7), dp(12), dp(7));
        topProviderPill.setBackground(roundedBg(BG_SURFACE, BORDER_STRONG, 18));
        topProviderPill.setOnClickListener(v -> openSettingsDialog());
        LinearLayout.LayoutParams pillLp = new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        pillLp.setMargins(dp(8), 0, dp(8), 0);
        topBar.addView(topProviderPill, pillLp);

        Button wsBtn = makePillButton("Files", BG_SURFACE, TEXT_PRIMARY);
        wsBtn.setOnClickListener(v -> openWorkspaceDialog());
        topBar.addView(wsBtn);

        main.addView(topBar, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        // Active Project Banner (hidden when in general chat)
        projectBanner = new TextView(this);
        projectBanner.setVisibility(View.GONE);
        projectBanner.setTextColor(TEXT_SECONDARY);
        projectBanner.setTextSize(12f);
        projectBanner.setBackgroundColor(Color.parseColor("#111116"));
        projectBanner.setPadding(dp(14), dp(6), dp(14), dp(6));
        projectBanner.setOnClickListener(v -> openWorkspaceDialog());
        main.addView(projectBanner);

        // Status indicator while Rust harness works
        statusBarText = new TextView(this);
        statusBarText.setVisibility(View.GONE);
        statusBarText.setTextColor(COLOR_WARN);
        statusBarText.setTextSize(12f);
        statusBarText.setPadding(dp(14), dp(6), dp(14), dp(6));
        statusBarText.setBackgroundColor(Color.parseColor("#14120A"));
        main.addView(statusBarText);

        // Chat RecyclerView
        chatRecycler = new RecyclerView(this);
        chatRecycler.setBackgroundColor(BG_BASE);
        LinearLayoutManager lm = new LinearLayoutManager(this);
        lm.setStackFromEnd(true);
        chatRecycler.setLayoutManager(lm);
        chatAdapter = new ChatAdapter();
        chatRecycler.setAdapter(chatAdapter);
        main.addView(chatRecycler, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        ));

        // Composer Bar
        LinearLayout composerWrap = new LinearLayout(this);
        composerWrap.setOrientation(LinearLayout.VERTICAL);
        composerWrap.setBackgroundColor(BG_BASE);
        composerWrap.setPadding(dp(10), dp(6), dp(10), dp(10));

        LinearLayout composerBox = new LinearLayout(this);
        composerBox.setOrientation(LinearLayout.VERTICAL);
        composerBox.setBackground(roundedBg(BG_SURFACE, BORDER_STRONG, 18));
        composerBox.setPadding(dp(12), dp(8), dp(10), dp(8));

        composerInput = new EditText(this);
        composerInput.setHint("Ask MonoAI Rust Harness (/plan, /review, /fix, /init)...");
        composerInput.setHintTextColor(TEXT_MUTED);
        composerInput.setTextColor(TEXT_PRIMARY);
        composerInput.setTextSize(14.5f);
        composerInput.setBackground(null);
        composerInput.setMaxLines(5);
        composerInput.setTextDirection(View.TEXT_DIRECTION_ANY_RTL);
        composerBox.addView(composerInput, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        ));

        LinearLayout toolRow = new LinearLayout(this);
        toolRow.setOrientation(LinearLayout.HORIZONTAL);
        toolRow.setGravity(Gravity.CENTER_VERTICAL);
        toolRow.setPadding(0, dp(6), 0, 0);

        modeChip = new TextView(this);
        modeChip.setText("Mode: Agent ▾");
        modeChip.setTextColor(TEXT_PRIMARY);
        modeChip.setTextSize(12f);
        modeChip.setPadding(dp(10), dp(5), dp(10), dp(5));
        modeChip.setBackground(roundedBg(Color.parseColor("#24242D"), BORDER_SUBTLE, 9));
        modeChip.setOnClickListener(v -> cycleHarnessMode());
        toolRow.addView(modeChip);

        Button diffBtn = makePillButton("Diff", Color.parseColor("#1D1D24"), TEXT_SECONDARY);
        LinearLayout.LayoutParams dLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        dLp.setMargins(dp(6), 0, 0, 0);
        diffBtn.setOnClickListener(v -> openDiffDialog());
        toolRow.addView(diffBtn, dLp);

        View spacer = new View(this);
        toolRow.addView(spacer, new LinearLayout.LayoutParams(0, 1, 1f));

        sendButton = new Button(this);
        sendButton.setText("Send");
        sendButton.setAllCaps(false);
        sendButton.setTextColor(Color.parseColor("#09090B"));
        sendButton.setTextSize(13f);
        sendButton.setTypeface(Typeface.DEFAULT_BOLD);
        sendButton.setBackground(roundedBg(TEXT_PRIMARY, Color.TRANSPARENT, 10));
        sendButton.setPadding(dp(14), dp(6), dp(14), dp(6));
        sendButton.setMinHeight(0);
        sendButton.setMinimumHeight(0);
        sendButton.setOnClickListener(v -> sendCurrentPrompt());
        toolRow.addView(sendButton);

        composerBox.addView(toolRow);
        composerWrap.addView(composerBox);
        main.addView(composerWrap);

        // LEFT SIDEBAR DRAWER (SEPARATED PROJECTS & CHATS)
        ScrollView drawerScroll = new ScrollView(this);
        drawerScroll.setBackgroundColor(BG_SIDEBAR);
        DrawerLayout.LayoutParams dlp = new DrawerLayout.LayoutParams(dp(290), ViewGroup.LayoutParams.MATCH_PARENT);
        dlp.gravity = GravityCompat.START;
        drawerLayout.addView(drawerScroll, dlp);

        LinearLayout drawerContent = new LinearLayout(this);
        drawerContent.setOrientation(LinearLayout.VERTICAL);
        drawerContent.setPadding(dp(14), dp(16), dp(14), dp(20));
        drawerScroll.addView(drawerContent);

        TextView brand = new TextView(this);
        brand.setText("MonoAI · Rust Core");
        brand.setTextColor(TEXT_PRIMARY);
        brand.setTextSize(19f);
        brand.setTypeface(Typeface.SERIF, Typeface.BOLD);
        drawerContent.addView(brand);

        Button newChatBtn = makeFullButton("+ New General Chat", BG_SURFACE, TEXT_PRIMARY);
        newChatBtn.setOnClickListener(v -> {
            callRustAsync("{\"action\":\"new_chat\",\"exitProject\":true}", null);
            drawerLayout.closeDrawer(GravityCompat.START);
        });
        LinearLayout.LayoutParams ncLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        ncLp.setMargins(0, dp(12), 0, dp(12));
        drawerContent.addView(newChatBtn, ncLp);

        // Projects Section Header
        LinearLayout projHead = new LinearLayout(this);
        projHead.setGravity(Gravity.CENTER_VERTICAL);
        TextView pTitle = new TextView(this);
        pTitle.setText("PROJECTS");
        pTitle.setTextColor(TEXT_MUTED);
        pTitle.setTextSize(11.5f);
        pTitle.setTypeface(Typeface.DEFAULT_BOLD);
        projHead.addView(pTitle, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        Button newProjBtn = makePillButton("+ New", BG_SURFACE, TEXT_PRIMARY);
        newProjBtn.setOnClickListener(v -> openProjectDialog(null));
        projHead.addView(newProjBtn);
        drawerContent.addView(projHead);

        projectsListContainer = new LinearLayout(this);
        projectsListContainer.setOrientation(LinearLayout.VERTICAL);
        projectsListContainer.setPadding(0, dp(6), 0, dp(10));
        drawerContent.addView(projectsListContainer);

        View divider = new View(this);
        divider.setBackgroundColor(BORDER_SUBTLE);
        drawerContent.addView(divider, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(1)));

        // Chats Section Header
        TextView cTitle = new TextView(this);
        cTitle.setText("CHATS");
        cTitle.setTextColor(TEXT_MUTED);
        cTitle.setTextSize(11.5f);
        cTitle.setTypeface(Typeface.DEFAULT_BOLD);
        cTitle.setPadding(0, dp(12), 0, dp(6));
        drawerContent.addView(cTitle);

        chatsListContainer = new LinearLayout(this);
        chatsListContainer.setOrientation(LinearLayout.VERTICAL);
        drawerContent.addView(chatsListContainer);

        Button settingsBtn = makeFullButton("API & Provider Settings", BG_SURFACE, TEXT_PRIMARY);
        settingsBtn.setOnClickListener(v -> {
            drawerLayout.closeDrawer(GravityCompat.START);
            openSettingsDialog();
        });
        LinearLayout.LayoutParams sbLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        sbLp.setMargins(0, dp(18), 0, 0);
        drawerContent.addView(settingsBtn, sbLp);

        return drawerLayout;
    }

    private Button makePillButton(String text, int bg, int fg) {
        Button b = new Button(this);
        b.setText(text);
        b.setAllCaps(false);
        b.setTextColor(fg);
        b.setTextSize(12f);
        b.setBackground(roundedBg(bg, BORDER_SUBTLE, 9));
        b.setPadding(dp(10), dp(5), dp(10), dp(5));
        b.setMinHeight(0);
        b.setMinimumHeight(0);
        b.setMinWidth(0);
        b.setMinimumWidth(0);
        return b;
    }

    private Button makeFullButton(String text, int bg, int fg) {
        Button b = makePillButton(text, bg, fg);
        b.setPadding(dp(12), dp(10), dp(12), dp(10));
        return b;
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
                            refreshUI();
                        }
                    }
                    if (cb != null) {
                        cb.onDone(resp);
                    }
                });
            } catch (Exception e) {
                runOnUiThread(() -> toast("Rust Core Error: " + e.getMessage()));
            }
        });
    }

    private void refreshUI() {
        if (appState == null) return;
        JSONObject settings = appState.optJSONObject("settings");
        if (settings != null) {
            String provKey = settings.optString("provider", "nvidia");
            String provLabel = provKey.toUpperCase();
            for (int i = 0; i < PROVIDER_KEYS.length; i++) {
                if (PROVIDER_KEYS[i].equals(provKey)) {
                    provLabel = PROVIDER_LABELS[i];
                    break;
                }
            }
            topProviderPill.setText("Mono Core · " + provLabel);
            String mode = settings.optString("harness_mode", "agent");
            modeChip.setText("Mode: " + capitalize(mode) + " ▾");
        }

        // Active project banner
        String activeProjId = appState.isNull("active_project_id") ? "" : appState.optString("active_project_id", "");
        JSONArray projects = appState.optJSONArray("projects");
        if (!activeProjId.isEmpty() && projects != null) {
            String pName = "Project";
            for (int i = 0; i < projects.length(); i++) {
                JSONObject p = projects.optJSONObject(i);
                if (p != null && activeProjId.equals(p.optString("id"))) {
                    pName = p.optString("name", "Project");
                    break;
                }
            }
            projectBanner.setText("Project: " + pName + "  ·  Tap to edit Files / MONO.md");
            projectBanner.setVisibility(View.VISIBLE);
        } else {
            projectBanner.setVisibility(View.GONE);
        }

        // Render Projects Sidebar
        projectsListContainer.removeAllViews();
        if (projects != null) {
            for (int i = 0; i < projects.length(); i++) {
                JSONObject p = projects.optJSONObject(i);
                if (p == null) continue;
                final String pid = p.optString("id");
                final String pname = p.optString("name", "Project");
                boolean active = pid.equals(activeProjId);

                LinearLayout row = new LinearLayout(this);
                row.setGravity(Gravity.CENTER_VERTICAL);
                row.setPadding(dp(8), dp(6), dp(6), dp(6));
                row.setBackground(roundedBg(active ? Color.parseColor("#22222A") : Color.TRANSPARENT, Color.TRANSPARENT, 9));

                TextView tv = new TextView(this);
                tv.setText((p.optBoolean("starred") ? "★ " : "◫ ") + pname);
                tv.setTextColor(active ? TEXT_PRIMARY : TEXT_SECONDARY);
                tv.setTextSize(13.5f);
                tv.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_project");
                        r.put("projectId", pid);
                        callRustAsync(r.toString(), null);
                        drawerLayout.closeDrawer(GravityCompat.START);
                    } catch (Exception ignored) {}
                });
                row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                TextView del = new TextView(this);
                del.setText("✕");
                del.setTextColor(COLOR_ERR);
                del.setPadding(dp(8), dp(4), dp(8), dp(4));
                del.setOnClickListener(v -> confirmDeleteProject(pid, pname));
                row.addView(del);

                projectsListContainer.addView(row);
            }
        }

        // Render General Chats Sidebar (or Project Chats when inside a project)
        chatsListContainer.removeAllViews();
        JSONArray chats = appState.optJSONArray("chats");
        String activeChatId = appState.isNull("active_chat_id") ? "" : appState.optString("active_chat_id", "");
        if (chats != null) {
            int count = 0;
            for (int i = 0; i < chats.length(); i++) {
                JSONObject c = chats.optJSONObject(i);
                if (c == null) continue;
                String cProjId = c.isNull("project_id") ? "" : c.optString("project_id", "");
                if (!cProjId.equals(activeProjId)) continue;
                count++;
                final String cid = c.optString("id");
                final String ctitle = c.optString("title", "Chat");
                boolean active = cid.equals(activeChatId);

                LinearLayout row = new LinearLayout(this);
                row.setGravity(Gravity.CENTER_VERTICAL);
                row.setPadding(dp(8), dp(6), dp(6), dp(6));
                row.setBackground(roundedBg(active ? Color.parseColor("#22222A") : Color.TRANSPARENT, Color.TRANSPARENT, 9));

                TextView tv = new TextView(this);
                tv.setText("○ " + ctitle);
                tv.setTextColor(active ? TEXT_PRIMARY : TEXT_SECONDARY);
                tv.setTextSize(13f);
                tv.setSingleLine(true);
                tv.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "select_chat");
                        r.put("chatId", cid);
                        callRustAsync(r.toString(), null);
                        drawerLayout.closeDrawer(GravityCompat.START);
                    } catch (Exception ignored) {}
                });
                tv.setOnLongClickListener(v -> {
                    openRenameChatDialog(cid, ctitle);
                    return true;
                });
                row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                TextView del = new TextView(this);
                del.setText("✕");
                del.setTextColor(COLOR_ERR);
                del.setPadding(dp(8), dp(4), dp(8), dp(4));
                del.setOnClickListener(v -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "delete_chat");
                        r.put("chatId", cid);
                        callRustAsync(r.toString(), null);
                    } catch (Exception ignored) {}
                });
                row.addView(del);

                chatsListContainer.addView(row);
            }
            if (count == 0) {
                TextView empty = new TextView(this);
                empty.setText("No chats yet");
                empty.setTextColor(TEXT_MUTED);
                empty.setTextSize(12f);
                empty.setPadding(dp(8), dp(4), dp(8), dp(4));
                chatsListContainer.addView(empty);
            }
        }

        // Update chat messages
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
        chatAdapter.setMessages(msgs);
        if (!msgs.isEmpty()) {
            chatRecycler.scrollToPosition(msgs.size() - 1);
        }
    }

    private void cycleHarnessMode() {
        String[] modes = {"agent", "plan", "review", "chat"};
        String cur = appState.optJSONObject("settings") != null
                ? appState.optJSONObject("settings").optString("harness_mode", "agent")
                : "agent";
        int nextIdx = 0;
        for (int i = 0; i < modes.length; i++) {
            if (modes[i].equals(cur)) {
                nextIdx = (i + 1) % modes.length;
                break;
            }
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
        statusBarText.setText("Rust Harness running (Zero CORS)...");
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

    private void openSettingsDialog() {
        JSONObject s = appState.optJSONObject("settings");
        if (s == null) s = new JSONObject();

        ScrollView scroll = new ScrollView(this);
        scroll.setBackgroundColor(BG_SURFACE);
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setPadding(dp(16), dp(14), dp(16), dp(14));
        scroll.addView(box);

        TextView pLbl = makeLabel("Provider (Native Rust TLS — Zero CORS)");
        box.addView(pLbl);
        Spinner provSpinner = new Spinner(this);
        ArrayAdapter<String> adapter = new ArrayAdapter<>(this, android.R.layout.simple_spinner_dropdown_item, PROVIDER_LABELS);
        provSpinner.setAdapter(adapter);
        String curProv = s.optString("provider", "nvidia");
        int selIdx = 0;
        for (int i = 0; i < PROVIDER_KEYS.length; i++) {
            if (PROVIDER_KEYS[i].equals(curProv)) { selIdx = i; break; }
        }
        provSpinner.setSelection(selIdx);
        box.addView(provSpinner);

        box.addView(makeLabel("API Key (auto-detects nvapi-, AIza, sk-or-, gsk_)"));
        EditText keyInput = makeDarkInput(s.optString("api_key", ""), "Paste API key...");
        keyInput.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD);
        box.addView(keyInput);

        box.addView(makeLabel("Base URL"));
        EditText urlInput = makeDarkInput(s.optString("base_url", PROVIDER_URLS[selIdx]), "https://...");
        box.addView(urlInput);

        box.addView(makeLabel("Backend Model ID (optional)"));
        EditText modelInput = makeDarkInput(s.optString("custom_model", ""), "e.g., qwen/qwen2.5-coder-32b-instruct");
        box.addView(modelInput);

        provSpinner.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener() {
            boolean first = true;
            @Override
            public void onItemSelected(android.widget.AdapterView<?> parent, View view, int pos, long id) {
                if (first) { first = false; return; }
                urlInput.setText(PROVIDER_URLS[pos]);
            }
            @Override
            public void onNothingSelected(android.widget.AdapterView<?> parent) {}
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
        testStatus.setTextColor(TEXT_SECONDARY);
        testStatus.setTextSize(12f);
        testStatus.setPadding(0, dp(6), 0, dp(4));

        LinearLayout modelsContainer = new LinearLayout(this);
        modelsContainer.setOrientation(LinearLayout.VERTICAL);

        Button testBtn = makeFullButton("Fetch Models & Test Connection (Rust TLS)", Color.parseColor("#24242E"), TEXT_PRIMARY);
        testBtn.setOnClickListener(v -> {
            testStatus.setText("Connecting via Rust TLS...");
            testStatus.setTextColor(COLOR_WARN);
            modelsContainer.removeAllViews();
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
                        testStatus.setText("Connected! Found " + len + " models (tap one):");
                        testStatus.setTextColor(COLOR_OK);
                        if (arr != null) {
                            for (int i = 0; i < Math.min(len, 16); i++) {
                                final String mId = arr.optString(i);
                                TextView chip = new TextView(this);
                                chip.setText(mId);
                                chip.setTextColor(TEXT_PRIMARY);
                                chip.setTextSize(12f);
                                chip.setTypeface(Typeface.MONOSPACE);
                                chip.setPadding(dp(8), dp(6), dp(8), dp(6));
                                chip.setBackground(roundedBg(BG_TOOL_CARD, BORDER_SUBTLE, 8));
                                chip.setOnClickListener(cv -> {
                                    modelInput.setText(mId);
                                    toast("Selected " + mId);
                                });
                                LinearLayout.LayoutParams mlp = new LinearLayout.LayoutParams(
                                        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                                );
                                mlp.setMargins(0, dp(3), 0, 0);
                                modelsContainer.addView(chip, mlp);
                            }
                        }
                    } else {
                        testStatus.setText("Failed: " + resp.optString("error", "Unknown error"));
                        testStatus.setTextColor(COLOR_ERR);
                    }
                });
            } catch (Exception ignored) {}
        });
        LinearLayout.LayoutParams tLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        tLp.setMargins(0, dp(10), 0, 0);
        box.addView(testBtn, tLp);
        box.addView(testStatus);
        box.addView(modelsContainer);

        new AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert)
                .setTitle("Mono Core · API Settings")
                .setView(scroll)
                .setPositiveButton("Save", (d, w) -> {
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
                })
                .setNegativeButton("Cancel", null)
                .show();
    }

    private void openWorkspaceDialog() {
        JSONObject scope = getActiveScopeJson();
        JSONObject files = scope != null ? scope.optJSONObject("files") : new JSONObject();
        if (files == null) files = new JSONObject();

        ScrollView scroll = new ScrollView(this);
        scroll.setBackgroundColor(BG_SURFACE);
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setPadding(dp(14), dp(12), dp(14), dp(12));
        scroll.addView(box);

        box.addView(makeLabel("MONO.md (Project Instructions)"));
        EditText instrEd = makeDarkInput(scope != null ? scope.optString("instructions", "") : "", "Project rules...");
        instrEd.setSingleLine(false);
        instrEd.setMinLines(3);
        box.addView(instrEd);

        box.addView(makeLabel("Workspace Files (tap to edit)"));
        List<String> names = new ArrayList<>();
        Iterator<String> it = files.keys();
        while (it.hasNext()) names.add(it.next());

        for (String fname : names) {
            final String content = files.optString(fname, "");
            LinearLayout row = new LinearLayout(this);
            row.setGravity(Gravity.CENTER_VERTICAL);
            row.setPadding(dp(8), dp(7), dp(8), dp(7));
            row.setBackground(roundedBg(BG_TOOL_CARD, BORDER_SUBTLE, 9));

            TextView tv = new TextView(this);
            tv.setText("📄 " + fname);
            tv.setTextColor(TEXT_PRIMARY);
            tv.setTypeface(Typeface.MONOSPACE);
            tv.setTextSize(12.5f);
            tv.setOnClickListener(v -> openFileEditorDialog(fname, content));
            row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

            TextView del = new TextView(this);
            del.setText("✕");
            del.setTextColor(COLOR_ERR);
            del.setPadding(dp(8), dp(2), dp(6), dp(2));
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
            rlp.setMargins(0, dp(4), 0, 0);
            box.addView(row, rlp);
        }

        new AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert)
                .setTitle("Workspace Files & MONO.md")
                .setView(scroll)
                .setPositiveButton("Save MONO.md", (d, w) -> {
                    try {
                        JSONObject r = new JSONObject();
                        r.put("action", "update_knowledge");
                        r.put("instructions", instrEd.getText().toString());
                        r.put("notes", scope != null ? scope.optString("notes", "") : "");
                        callRustAsync(r.toString(), null);
                        toast("MONO.md saved");
                    } catch (Exception ignored) {}
                })
                .setNeutralButton("+ New File", (d, w) -> openFileEditorDialog("script.rs", ""))
                .setNegativeButton("Close", null)
                .show();
    }

    private void openFileEditorDialog(String initPath, String initContent) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setBackgroundColor(BG_SURFACE);
        box.setPadding(dp(14), dp(12), dp(14), dp(12));

        EditText pathEd = makeDarkInput(initPath, "File path (e.g. main.rs)");
        EditText bodyEd = makeDarkInput(initContent, "Code...");
        bodyEd.setSingleLine(false);
        bodyEd.setMinLines(10);
        bodyEd.setTypeface(Typeface.MONOSPACE);
        bodyEd.setTextSize(12.5f);
        box.addView(pathEd);
        box.addView(bodyEd);

        new AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert)
                .setTitle("Edit File")
                .setView(box)
                .setPositiveButton("Save File", (d, w) -> {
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
            sv.setBackgroundColor(BG_TOOL_CARD);
            TextView tv = new TextView(this);
            tv.setText(diff);
            tv.setTypeface(Typeface.MONOSPACE);
            tv.setTextColor(TEXT_PRIMARY);
            tv.setTextSize(11.5f);
            tv.setPadding(dp(12), dp(12), dp(12), dp(12));
            sv.addView(tv);

            new AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert)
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
        box.setBackgroundColor(BG_SURFACE);
        box.setPadding(dp(14), dp(12), dp(14), dp(12));

        EditText nameEd = makeDarkInput(existing != null ? existing.optString("name", "") : "", "Project name");
        EditText descEd = makeDarkInput(existing != null ? existing.optString("desc", "") : "", "Short description");
        EditText instrEd = makeDarkInput(existing != null ? existing.optString("instructions", "") : "Keep code modular and clean.", "MONO.md rules");
        instrEd.setSingleLine(false);
        instrEd.setMinLines(3);
        box.addView(nameEd);
        box.addView(descEd);
        box.addView(instrEd);

        new AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert)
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
                        drawerLayout.closeDrawer(GravityCompat.START);
                    } catch (Exception ignored) {}
                })
                .setNegativeButton("Cancel", null)
                .show();
    }

    private void confirmDeleteProject(String pid, String pname) {
        new AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert)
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
        EditText ed = makeDarkInput(curTitle, "Chat title");
        new AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert)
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

    private TextView makeLabel(String txt) {
        TextView tv = new TextView(this);
        tv.setText(txt);
        tv.setTextColor(TEXT_SECONDARY);
        tv.setTextSize(12f);
        tv.setPadding(0, dp(8), 0, dp(4));
        return tv;
    }

    private EditText makeDarkInput(String val, String hint) {
        EditText ed = new EditText(this);
        ed.setText(val);
        ed.setHint(hint);
        ed.setTextColor(TEXT_PRIMARY);
        ed.setHintTextColor(TEXT_MUTED);
        ed.setTextSize(13.5f);
        ed.setPadding(dp(10), dp(8), dp(10), dp(8));
        ed.setBackground(roundedBg(BG_TOOL_CARD, BORDER_SUBTLE, 9));
        ed.setTextDirection(View.TEXT_DIRECTION_ANY_RTL);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        lp.setMargins(0, dp(2), 0, dp(6));
        ed.setLayoutParams(lp);
        return ed;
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
            root.setPadding(dp(12), dp(6), dp(12), dp(6));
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
                bubble.setTextColor(TEXT_PRIMARY);
                bubble.setTextSize(14.5f);
                bubble.setTextDirection(View.TEXT_DIRECTION_ANY_RTL);
                bubble.setBackground(roundedBg(BG_USER_BUBBLE, BORDER_STRONG, 18));
                bubble.setPadding(dp(14), dp(10), dp(14), dp(10));
                holder.root.addView(bubble, new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
                ));
            } else {
                holder.root.setGravity(Gravity.START);

                LinearLayout head = new LinearLayout(MainActivity.this);
                head.setGravity(Gravity.CENTER_VERTICAL);
                TextView brand = new TextView(MainActivity.this);
                brand.setText("MonoAI · " + capitalize(m.optString("mode", "agent")));
                brand.setTextColor(TEXT_SECONDARY);
                brand.setTextSize(12f);
                brand.setTypeface(Typeface.SERIF, Typeface.BOLD);
                head.addView(brand, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                TextView copyBtn = new TextView(MainActivity.this);
                copyBtn.setText("Copy");
                copyBtn.setTextColor(TEXT_MUTED);
                copyBtn.setTextSize(11.5f);
                copyBtn.setPadding(dp(8), dp(2), dp(4), dp(2));
                copyBtn.setOnClickListener(v -> copyToClipboard(content));
                head.addView(copyBtn);
                holder.root.addView(head);

                String thought = m.optString("thought", "");
                if (!thought.trim().isEmpty()) {
                    TextView th = new TextView(MainActivity.this);
                    th.setText("Plan / Reasoning:\n" + thought);
                    th.setTextColor(TEXT_SECONDARY);
                    th.setTextSize(12f);
                    th.setTextDirection(View.TEXT_DIRECTION_ANY_RTL);
                    th.setBackground(roundedBg(BG_TOOL_CARD, BORDER_SUBTLE, 10));
                    th.setPadding(dp(10), dp(8), dp(10), dp(8));
                    LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(
                            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                    );
                    tlp.setMargins(0, dp(4), 0, dp(6));
                    holder.root.addView(th, tlp);
                }

                JSONArray tools = m.optJSONArray("tool_runs");
                if (tools != null) {
                    for (int t = 0; t < tools.length(); t++) {
                        JSONObject tr = tools.optJSONObject(t);
                        if (tr == null) continue;
                        String st = tr.optString("status", "ok");
                        int stroke = "ok".equals(st) ? Color.parseColor("#245238") : Color.parseColor("#6E2A2A");
                        TextView tc = new TextView(MainActivity.this);
                        StringBuilder sb = new StringBuilder();
                        sb.append("[").append(tr.optString("name").toUpperCase()).append("] ")
                          .append(tr.optString("target")).append(" — ").append(tr.optString("status_label"));
                        String diff = tr.optString("diff", "");
                        if (!diff.isEmpty()) sb.append("\n").append(diff);
                        tc.setText(sb.toString());
                        tc.setTextColor("ok".equals(st) ? COLOR_OK : COLOR_ERR);
                        tc.setTypeface(Typeface.MONOSPACE);
                        tc.setTextSize(11f);
                        tc.setBackground(roundedBg(BG_TOOL_CARD, stroke, 10));
                        tc.setPadding(dp(10), dp(7), dp(10), dp(7));
                        LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
                        );
                        clp.setMargins(0, dp(2), 0, dp(4));
                        holder.root.addView(tc, clp);
                    }
                }

                TextView body = new TextView(MainActivity.this);
                body.setText(content);
                body.setTextColor(TEXT_PRIMARY);
                body.setTextSize(14.5f);
                body.setTextDirection(View.TEXT_DIRECTION_ANY_RTL);
                body.setTextIsSelectable(true);
                body.setPadding(0, dp(4), 0, dp(4));
                holder.root.addView(body);

                String cpId = m.isNull("checkpoint_id") ? "" : m.optString("checkpoint_id", "");
                if (!cpId.isEmpty()) {
                    Button cpBtn = makePillButton("↺ Restore Checkpoint", BG_SURFACE, TEXT_SECONDARY);
                    cpBtn.setOnClickListener(v -> {
                        try {
                            JSONObject r = new JSONObject();
                            r.put("action", "restore_checkpoint");
                            r.put("checkpointId", cpId);
                            callRustAsync(r.toString(), res -> toast("Checkpoint restored"));
                        } catch (Exception ignored) {}
                    });
                    holder.root.addView(cpBtn);
                }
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
