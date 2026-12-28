package com.monoai.rust;

import android.animation.Animator;
import android.animation.AnimatorListenerAdapter;
import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.PathMeasure;
import android.graphics.RadialGradient;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.animation.PathInterpolator;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;

public class MonoSplashOverlay extends FrameLayout {

    private final LogoTraceView logoTraceView;
    private final TextView titleView;
    private final TextView tagView;
    private ValueAnimator traceAnim;

    public MonoSplashOverlay(Context context) {
        super(context);
        setBackgroundColor(Color.parseColor("#050506"));
        setClickable(true);
        setFocusable(true);
        setLayerType(LAYER_TYPE_HARDWARE, null);

        LinearLayout center = new LinearLayout(context);
        center.setOrientation(LinearLayout.VERTICAL);
        center.setGravity(Gravity.CENTER_HORIZONTAL);
        LayoutParams clp = new LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT
        );
        clp.gravity = Gravity.CENTER;
        addView(center, clp);

        logoTraceView = new LogoTraceView(context);
        center.addView(logoTraceView, new LinearLayout.LayoutParams(dp(118), dp(118)));

        titleView = new TextView(context);
        titleView.setText("MonoAI");
        titleView.setTextColor(Color.parseColor("#ECECEF"));
        titleView.setTextSize(28f);
        titleView.setTypeface(Typeface.SERIF, Typeface.BOLD);
        titleView.setGravity(Gravity.CENTER);
        titleView.setAlpha(0f);
        titleView.setTranslationY(dp(14));
        LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        tlp.topMargin = dp(12);
        center.addView(titleView, tlp);

        tagView = new TextView(context);
        tagView.setText("HARNESS");
        tagView.setTextColor(Color.parseColor("#A1A1AA"));
        tagView.setTextSize(11f);
        tagView.setLetterSpacing(0.24f);
        tagView.setTypeface(Typeface.MONOSPACE);
        tagView.setGravity(Gravity.CENTER);
        tagView.setAlpha(0f);
        tagView.setTranslationY(dp(10));
        LinearLayout.LayoutParams glp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT
        );
        glp.topMargin = dp(4);
        center.addView(tagView, glp);
    }

    private int dp(int v) {
        return (int) TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP, v, getResources().getDisplayMetrics()
        );
    }

    public void playAndDismiss() {
        PathInterpolator silky = new PathInterpolator(0.22f, 1f, 0.36f, 1f);

        logoTraceView.setScaleX(0.86f);
        logoTraceView.setScaleY(0.86f);
        logoTraceView.animate()
                .scaleX(1f)
                .scaleY(1f)
                .setDuration(780)
                .setInterpolator(silky)
                .start();

        traceAnim = ValueAnimator.ofFloat(0f, 1f);
        traceAnim.setDuration(860);
        traceAnim.setInterpolator(silky);
        traceAnim.addUpdateListener(a -> logoTraceView.setTraceProgress((float) a.getAnimatedValue()));
        traceAnim.start();

        titleView.animate()
                .alpha(1f)
                .translationY(0f)
                .setStartDelay(260)
                .setDuration(440)
                .setInterpolator(silky)
                .start();

        tagView.animate()
                .alpha(1f)
                .translationY(0f)
                .setStartDelay(380)
                .setDuration(400)
                .setInterpolator(silky)
                .start();

        postDelayed(() -> animate()
                .alpha(0f)
                .scaleX(1.04f)
                .scaleY(1.04f)
                .setDuration(360)
                .setInterpolator(silky)
                .setListener(new AnimatorListenerAdapter() {
                    @Override
                    public void onAnimationEnd(Animator animation) {
                        setLayerType(LAYER_TYPE_NONE, null);
                        if (getParent() instanceof ViewGroup) {
                            ((ViewGroup) getParent()).removeView(MonoSplashOverlay.this);
                        }
                    }
                })
                .start(), 1260);
    }

    @Override
    protected void onDetachedFromWindow() {
        if (traceAnim != null) {
            traceAnim.cancel();
            traceAnim = null;
        }
        super.onDetachedFromWindow();
    }

    private static class LogoTraceView extends View {
        private float progress = 0f;
        private final Paint glowPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint badgePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint ringPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint strokePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Path fullPath = new Path();
        private final Path drawPath = new Path();
        private PathMeasure measure;
        private float pathLen = 0f;
        private int lastSize = 0;

        LogoTraceView(Context context) {
            super(context);
            badgePaint.setColor(Color.parseColor("#0D0D11"));
            badgePaint.setStyle(Paint.Style.FILL);

            ringPaint.setColor(Color.parseColor("#2E2E36"));
            ringPaint.setStyle(Paint.Style.STROKE);

            strokePaint.setColor(Color.parseColor("#ECECEF"));
            strokePaint.setStyle(Paint.Style.STROKE);
            strokePaint.setStrokeCap(Paint.Cap.ROUND);
            strokePaint.setStrokeJoin(Paint.Join.ROUND);
        }

        void setTraceProgress(float p) {
            this.progress = Math.max(0f, Math.min(1f, p));
            invalidate();
        }

        private void rebuildPath(int w, int h) {
            int size = Math.min(w, h);
            if (size <= 0 || size == lastSize) return;
            lastSize = size;
            float cx = w * 0.5f;
            float cy = h * 0.5f;

            glowPaint.setShader(new RadialGradient(
                    cx, cy, size * 0.49f,
                    Color.argb(52, 228, 228, 236),
                    Color.TRANSPARENT,
                    Shader.TileMode.CLAMP
            ));
            ringPaint.setStrokeWidth(Math.max(2f, size * 0.014f));

            float pad = size * 0.22f;
            float span = size - pad * 2f;
            float ox = (w - span) * 0.5f;
            float oy = (h - span) * 0.5f;
            strokePaint.setStrokeWidth(Math.max(4f, span * 0.082f));

            fullPath.reset();
            fullPath.moveTo(ox + 0.665f * span, oy + 0.495f * span);
            fullPath.cubicTo(ox + 0.59f * span, oy + 0.56f * span, ox + 0.42f * span, oy + 0.74f * span, ox + 0.31f * span, oy + 0.82f * span);
            fullPath.cubicTo(ox + 0.21f * span, oy + 0.88f * span, ox + 0.13f * span, oy + 0.77f * span, ox + 0.20f * span, oy + 0.65f * span);
            fullPath.cubicTo(ox + 0.29f * span, oy + 0.48f * span, ox + 0.41f * span, oy + 0.25f * span, ox + 0.46f * span, oy + 0.17f * span);
            fullPath.cubicTo(ox + 0.485f * span, oy + 0.13f * span, ox + 0.515f * span, oy + 0.13f * span, ox + 0.54f * span, oy + 0.17f * span);
            fullPath.cubicTo(ox + 0.59f * span, oy + 0.25f * span, ox + 0.71f * span, oy + 0.48f * span, ox + 0.80f * span, oy + 0.65f * span);
            fullPath.cubicTo(ox + 0.87f * span, oy + 0.77f * span, ox + 0.79f * span, oy + 0.88f * span, ox + 0.69f * span, oy + 0.82f * span);
            fullPath.cubicTo(ox + 0.58f * span, oy + 0.74f * span, ox + 0.41f * span, oy + 0.56f * span, ox + 0.335f * span, oy + 0.495f * span);

            measure = new PathMeasure(fullPath, false);
            pathLen = measure.getLength();
        }

        @Override
        protected void onDraw(Canvas canvas) {
            super.onDraw(canvas);
            rebuildPath(getWidth(), getHeight());
            float cx = getWidth() * 0.5f;
            float cy = getHeight() * 0.5f;
            float size = Math.min(getWidth(), getHeight());

            glowPaint.setAlpha((int) (255 * progress));
            canvas.drawCircle(cx, cy, size * 0.49f, glowPaint);
            canvas.drawCircle(cx, cy, size * 0.38f, badgePaint);
            canvas.drawCircle(cx, cy, size * 0.38f, ringPaint);

            if (measure != null && pathLen > 0f && progress > 0.01f) {
                drawPath.reset();
                measure.getSegment(0f, pathLen * progress, drawPath, true);
                canvas.drawPath(drawPath, strokePaint);
            }
        }
    }
}
