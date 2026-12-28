package app.newlabs.studio;

import android.Manifest;
import android.annotation.SuppressLint;
import android.app.Activity;
import android.app.DownloadManager;
import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.ContentValues;
import android.content.Intent;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.content.res.Configuration;
import android.graphics.Bitmap;
import android.graphics.Color;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.provider.MediaStore;
import android.util.Base64;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.webkit.CookieManager;
import android.webkit.JavascriptInterface;
import android.webkit.PermissionRequest;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.URLUtil;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;
import android.window.OnBackInvokedDispatcher;
import androidx.webkit.WebViewAssetLoader;
import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStream;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;

/**
 * NewLabs pour Android : une fenêtre sur le site, et rien d'autre. Pas de deuxième serveur, pas de deuxième base, aucune règle de l'application ici.
 * Le téléphone n'ajoute que ce que le site ne peut pas faire seul : micro, choix de fichiers, téléchargements, bouton retour, panne de réseau.
 */
public class MainActivity extends Activity {
    private static final String LOCAL = "https://appassets.androidplatform.net";
    private static final int MICRO = 1, FICHIER = 2;
    private FrameLayout racine;
    private WebView web;
    private View panne;
    private String site;
    private String serveurEssai = "";
    private boolean rate;
    private long dernierRetour;
    private PermissionRequest demandeMicro;
    private ValueCallback<Uri[]> demandeFichier;

    @Override protected void onCreate(Bundle etat) {
        super.onCreate(etat);
        site = BuildConfig.SITE.isEmpty() ? LOCAL : BuildConfig.SITE;
        // Version d'essai : l'essai automatique choisit l'adresse. La version publiée ignore ce paramètre.
        if (BuildConfig.DEBUG) { WebView.setWebContentsDebuggingEnabled(true); String s = getIntent().getStringExtra("site"); if (s != null) site = s; s = getIntent().getStringExtra("serveur"); if (s != null) serveurEssai = s; }
        racine = new FrameLayout(this);
        racine.setOnApplyWindowInsetsListener((v, i) -> { marges(v, i); return i; });
        setContentView(racine);
        if (Build.VERSION.SDK_INT >= 33) getOnBackInvokedDispatcher().registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_DEFAULT, this::retour);
        if (vieux()) return;
        ouvrir(etat);
        plein(getResources().getConfiguration());
    }

    /** Android 15 et plus dessinent sous les barres du système et le clavier : la page s'arrête à leur bord. */
    private void marges(View v, WindowInsets i) {
        if (Build.VERSION.SDK_INT >= 30) { android.graphics.Insets b = i.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout() | WindowInsets.Type.ime()); v.setPadding(b.left, b.top, b.right, b.bottom); }
        else v.setPadding(i.getSystemWindowInsetLeft(), i.getSystemWindowInsetTop(), i.getSystemWindowInsetRight(), i.getSystemWindowInsetBottom());
    }

    /** Téléphone à l'horizontale : tout l'écran pour le studio. Un glissement depuis le bord fait revenir les barres. */
    private void plein(Configuration c) {
        boolean large = c.orientation == Configuration.ORIENTATION_LANDSCAPE && c.smallestScreenWidthDp < 600;
        if (Build.VERSION.SDK_INT >= 30) { WindowInsetsController k = getWindow().getInsetsController(); if (k == null) return; k.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE); if (large) k.hide(WindowInsets.Type.systemBars()); else k.show(WindowInsets.Type.systemBars()); }
        else getWindow().getDecorView().setSystemUiVisibility(large ? View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_FULLSCREEN : 0);
    }

    @Override public void onConfigurationChanged(Configuration c) { super.onConfigurationChanged(c); plein(c); }

    @SuppressLint("SetJavaScriptEnabled")
    private void ouvrir(Bundle etat) {
        web = new WebView(this);
        web.setBackgroundColor(Color.TRANSPARENT);
        web.setOverScrollMode(View.OVER_SCROLL_NEVER);
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true); s.setDomStorageEnabled(true); s.setMediaPlaybackRequiresUserGesture(false); s.setAllowFileAccess(false); s.setAllowContentAccess(false); /* un serveur en « http:// » : la page chiffre elle-même, et reseau.xml n'autorise que lui */ s.setMixedContentMode(BuildConfig.CLAIR || BuildConfig.DEBUG ? WebSettings.MIXED_CONTENT_ALWAYS_ALLOW : WebSettings.MIXED_CONTENT_NEVER_ALLOW); s.setSupportMultipleWindows(false); s.setTextZoom(100);
        s.setUserAgentString(s.getUserAgentString() + " NewLabsAndroid/" + BuildConfig.VERSION_NAME);
        CookieManager.getInstance().setAcceptThirdPartyCookies(web, false);
        web.addJavascriptInterface(new Pont(), "NewLabsAndroid");
        WebViewAssetLoader copie = new WebViewAssetLoader.Builder().addPathHandler("/", chemin -> new WebViewAssetLoader.AssetsPathHandler(this).handle("site/" + (chemin.isEmpty() ? "index.html" : chemin))).build();
        web.setWebViewClient(new WebViewClient() {
            @Override public WebResourceResponse shouldInterceptRequest(WebView v, WebResourceRequest q) { return site.equals(LOCAL) ? copie.shouldInterceptRequest(q.getUrl()) : null; }
            @Override public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest q) { if (chezNous(q.getUrl())) return false; if (q.isForMainFrame()) dehors(q.getUrl()); return true; }
            @Override public void onPageStarted(WebView v, String u, Bitmap i) { rate = false; }
            @Override public void onReceivedError(WebView v, WebResourceRequest q, WebResourceError e) { if (q.isForMainFrame()) echec(); }
            @Override public void onReceivedHttpError(WebView v, WebResourceRequest q, WebResourceResponse r) { if (q.isForMainFrame() && r.getStatusCode() >= 500) echec(); }
            @Override public void onPageFinished(WebView v, String u) { if (!rate && panne != null) { racine.removeView(panne); panne = null; } web.setVisibility(rate ? View.INVISIBLE : View.VISIBLE); }
            /** Le moteur de la page a été arrêté par le système (mémoire) : on repart, les projets sont enregistrés. */
            @Override public boolean onRenderProcessGone(WebView v, RenderProcessGoneDetail d) { racine.removeView(web); web.destroy(); ouvrir(null); return true; }
        });
        web.setWebChromeClient(new WebChromeClient() {
            @Override public void onPermissionRequest(PermissionRequest q) { runOnUiThread(() -> micro(q)); }
            @Override public boolean onShowFileChooser(WebView v, ValueCallback<Uri[]> f, FileChooserParams p) { return fichier(f, p); }
        });
        web.setDownloadListener((u, agent, disposition, type, taille) -> telecharger(u, agent, disposition, type));
        racine.addView(web, 0, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        if (etat == null || web.restoreState(etat) == null) web.loadUrl(site + "/");
    }

    private boolean chezNous(Uri u) { Uri s = Uri.parse(site); return s.getScheme().equals(u.getScheme()) && s.getHost().equals(u.getHost()) && s.getPort() == u.getPort(); }

    private void dehors(Uri u) {
        String s = u.getScheme() == null ? "" : u.getScheme();
        if (!s.equals("https") && !s.equals("http") && !s.equals("mailto") && !s.equals("tel")) return;
        try { startActivity(new Intent(s.equals("mailto") ? Intent.ACTION_SENDTO : s.equals("tel") ? Intent.ACTION_DIAL : Intent.ACTION_VIEW, u).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)); } catch (ActivityNotFoundException e) { Toast.makeText(this, R.string.aucune_app, Toast.LENGTH_LONG).show(); }
    }

    // ── Panne de réseau ──
    private void echec() {
        rate = true; web.setVisibility(View.INVISIBLE); if (panne != null) return;
        panne = message(R.string.hors_ligne, R.string.hors_ligne_texte, R.string.reessayer, () -> { rate = false; web.reload(); });
    }

    private View message(int titre, int texte, int bouton, Runnable action) {
        float d = getResources().getDisplayMetrics().density; LinearLayout l = new LinearLayout(this); l.setOrientation(LinearLayout.VERTICAL); l.setGravity(Gravity.CENTER); l.setPadding((int) (32 * d), 0, (int) (32 * d), 0); l.setBackgroundColor(getColor(R.color.fond));
        TextView h = new TextView(this), p = new TextView(this); h.setText(titre); h.setTextSize(22); h.setTextColor(Color.WHITE); h.setGravity(Gravity.CENTER); p.setText(texte); p.setTextSize(15); p.setTextColor(0xFFA9A9B8); p.setGravity(Gravity.CENTER); p.setPadding(0, (int) (12 * d), 0, (int) (24 * d));
        Button b = new Button(this); b.setText(bouton); b.setAllCaps(false); b.setTextColor(Color.WHITE); b.setBackgroundTintList(android.content.res.ColorStateList.valueOf(getColor(R.color.violet))); b.setMinHeight((int) (48 * d)); b.setOnClickListener(v -> action.run());
        l.addView(h); l.addView(p); l.addView(b, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT)); racine.addView(l, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)); return l;
    }

    /** Le moteur de pages d'Android se met à jour par le magasin. S'il est resté trop ancien, NewLabs s'afficherait mal : on le dit, avec le lien pour le mettre à jour. */
    private boolean vieux() {
        PackageInfo w = Build.VERSION.SDK_INT >= 26 ? WebView.getCurrentWebViewPackage() : null; if (w == null || w.versionName == null) return false; int v;
        try { v = Integer.parseInt(w.versionName.split("\\.")[0]); } catch (NumberFormatException e) { return false; } if (v >= 111) return false; String nom = w.packageName;
        panne = message(R.string.vieux, R.string.vieux_texte, R.string.mettre_a_jour, () -> { try { startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse("market://details?id=" + nom))); } catch (ActivityNotFoundException e) { dehors(Uri.parse("https://play.google.com/store/apps/details?id=" + nom)); } }); return true;
    }

    // ── Bouton retour : la page ferme d'abord ce qu'elle a d'ouvert, puis on recule, puis on quitte ──
    private void retour() {
        if (panne != null) { finish(); return; }
        web.evaluateJavascript("!!(window.newlabsRetour&&window.newlabsRetour())", r -> {
            if ("true".equals(r)) return; if (web.canGoBack()) { web.goBack(); return; }
            long t = System.currentTimeMillis(); if (t - dernierRetour < 2500) { moveTaskToBack(true); return; } dernierRetour = t; Toast.makeText(this, R.string.encore, Toast.LENGTH_SHORT).show();
        });
    }

    @SuppressLint("GestureBackNavigation") @SuppressWarnings("deprecation") @Override public void onBackPressed() { retour(); }

    // ── Micro : seulement pour notre page, et avec l'accord de la personne ──
    private void micro(PermissionRequest q) {
        boolean son = false; for (String r : q.getResources()) if (PermissionRequest.RESOURCE_AUDIO_CAPTURE.equals(r)) son = true; if (!son || !chezNous(q.getOrigin())) { q.deny(); return; }
        if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) { q.grant(new String[] { PermissionRequest.RESOURCE_AUDIO_CAPTURE }); return; }
        if (demandeMicro != null) demandeMicro.deny(); demandeMicro = q; requestPermissions(new String[] { Manifest.permission.RECORD_AUDIO }, MICRO);
    }

    @Override public void onRequestPermissionsResult(int code, String[] p, int[] r) { super.onRequestPermissionsResult(code, p, r); if (code != MICRO || demandeMicro == null) return; if (r.length > 0 && r[0] == PackageManager.PERMISSION_GRANTED) demandeMicro.grant(new String[] { PermissionRequest.RESOURCE_AUDIO_CAPTURE }); else demandeMicro.deny(); demandeMicro = null; }

    // ── Choisir un fichier à importer ou à publier ──
    private boolean fichier(ValueCallback<Uri[]> f, WebChromeClient.FileChooserParams p) {
        if (demandeFichier != null) demandeFichier.onReceiveValue(null); demandeFichier = f; List<String> types = new ArrayList<>(); boolean libre = false;
        for (String a : p.getAcceptTypes()) for (String t : a.split(",")) { t = t.trim(); if (t.contains("/")) types.add(t); else if (!t.isEmpty()) libre = true; /* une extension comme .newlabs n'a pas de type connu du téléphone */ }
        Intent i = new Intent(Intent.ACTION_GET_CONTENT).addCategory(Intent.CATEGORY_OPENABLE).setType(!libre && types.size() == 1 ? types.get(0) : "*/*").putExtra(Intent.EXTRA_ALLOW_MULTIPLE, p.getMode() == WebChromeClient.FileChooserParams.MODE_OPEN_MULTIPLE); if (!libre && types.size() > 1) i.putExtra(Intent.EXTRA_MIME_TYPES, types.toArray(new String[0]));
        try { startActivityForResult(Intent.createChooser(i, getString(R.string.choisir)), FICHIER); return true; } catch (ActivityNotFoundException e) { demandeFichier = null; return false; }
    }

    @Override protected void onActivityResult(int code, int r, Intent d) { super.onActivityResult(code, r, d); if (code != FICHIER || demandeFichier == null) return; List<Uri> L = new ArrayList<>(); if (r == RESULT_OK && d != null) { ClipData c = d.getClipData(); if (c != null) for (int i = 0; i < c.getItemCount(); i++) L.add(c.getItemAt(i).getUri()); else if (d.getData() != null) L.add(d.getData()); } demandeFichier.onReceiveValue(L.isEmpty() ? null : L.toArray(new Uri[0])); demandeFichier = null; }

    // ── Téléchargements ──
    private void telecharger(String u, String agent, String disposition, String type) {
        if (!URLUtil.isNetworkUrl(u)) return; String nom = URLUtil.guessFileName(u, disposition, type);
        DownloadManager.Request q = new DownloadManager.Request(Uri.parse(u)).setTitle(nom).setMimeType(type).addRequestHeader("User-Agent", agent).setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED);
        if (Build.VERSION.SDK_INT >= 29) q.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, nom); else q.setDestinationInExternalFilesDir(this, Environment.DIRECTORY_DOWNLOADS, nom);
        getSystemService(DownloadManager.class).enqueue(q); Toast.makeText(this, getString(R.string.telechargement, nom), Toast.LENGTH_SHORT).show();
    }

    /** Ce que la page peut demander au téléphone. Un export est fabriqué dans la page : il arrive ici par morceaux et va dans « Téléchargements ». */
    private final class Pont {
        private final Map<String, Object[]> ouverts = new ConcurrentHashMap<>();

        @JavascriptInterface public void ouvre(String u) { if (u != null && u.startsWith("https://")) runOnUiThread(() -> dehors(Uri.parse(u))); }

        /** Le serveur de l'essai automatique. Toujours vide dans la version publiée. */
        @JavascriptInterface public String serveurEssai() { return BuildConfig.DEBUG ? serveurEssai : ""; }

        @JavascriptInterface public String debut(String nom, String mime) {
            try {
                String n = nom.replaceAll("[\\\\/:*?\"<>|\\p{Cntrl}]", "-"), id = UUID.randomUUID().toString(); if (n.length() > 120) n = n.substring(n.length() - 120);
                if (Build.VERSION.SDK_INT >= 29) {
                    ContentValues v = new ContentValues(); v.put(MediaStore.Downloads.DISPLAY_NAME, n); v.put(MediaStore.Downloads.MIME_TYPE, mime == null || mime.isEmpty() ? "application/octet-stream" : mime); v.put(MediaStore.Downloads.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS + "/NewLabs"); v.put(MediaStore.Downloads.IS_PENDING, 1);
                    Uri u = getContentResolver().insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, v); if (u == null) return ""; ouverts.put(id, new Object[] { getContentResolver().openOutputStream(u), u, n });
                } else { File f = new File(getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS), n); ouverts.put(id, new Object[] { new FileOutputStream(f), null, n }); }
                return id;
            } catch (Exception e) { return ""; }
        }

        @JavascriptInterface public boolean morceau(String id, String b64) { Object[] o = ouverts.get(id); if (o == null) return false; try { ((OutputStream) o[0]).write(Base64.decode(b64, Base64.NO_WRAP)); return true; } catch (Exception e) { abandonne(id); return false; } }

        @JavascriptInterface public String fin(String id) { Object[] o = ouverts.remove(id); if (o == null) return ""; try { ((OutputStream) o[0]).close(); if (o[1] != null) { ContentValues v = new ContentValues(); v.put(MediaStore.Downloads.IS_PENDING, 0); getContentResolver().update((Uri) o[1], v, null, null); } return (String) o[2]; } catch (Exception e) { return ""; } }

        private void abandonne(String id) { Object[] o = ouverts.remove(id); if (o == null) return; try { ((OutputStream) o[0]).close(); } catch (Exception e) { /* déjà fermé */ } if (o[1] != null) getContentResolver().delete((Uri) o[1], null, null); }
    }

    @Override protected void onSaveInstanceState(Bundle b) { super.onSaveInstanceState(b); if (web != null) web.saveState(b); }

    /** Après la mise à jour demandée, on repart sans rien toucher. */
    @Override protected void onRestart() { super.onRestart(); if (web == null) recreate(); }

    @Override protected void onPause() { super.onPause(); CookieManager.getInstance().flush(); }

    @Override protected void onDestroy() { if (web != null) { racine.removeView(web); web.destroy(); } super.onDestroy(); }
}
