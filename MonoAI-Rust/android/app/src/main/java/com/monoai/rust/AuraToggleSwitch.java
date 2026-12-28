package com.monoai.rust;

import android.animation.ArgbEvaluator;
import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.RectF;
import android.util.TypedValue;
import android.view.View;
import android.view.animation.DecelerateInterpolator;

public class AuraToggleSwitch extends View {

    public interface OnCheckedChangeListener {
        void onCheckedChanged(boolean checked);
    }

    private boolean checked = false;
    private float animProgress = 0f;
    private int activeTrackColor = Color.parseColor("#4F67FF");
    private int inactiveTrackColor = Color.parseColor("#CBD2E0");
    private final Paint trackPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint thumbPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint shadowPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final RectF trackRect = new RectF();
    private final ArgbEvaluator argbEvaluator = new ArgbEvaluator();
    private ValueAnimator animator;
    private OnCheckedChangeListener listener;

    public AuraToggleSwitch(Context context) {
        super(context);
        thumbPaint.setColor(Color.WHITE);
        shadowPaint.setColor(Color.argb(38, 18, 22, 32));
        setClickable(true);
        setFocusable(true);
        setOnClickListener(v -> {
            setChecked(!checked, true);
            if (listener != null) {
                listener.onCheckedChanged(checked);
            }
        });
    }

    public void setTrackColors(int activeColor, int inactiveColor) {
        this.activeTrackColor = activeColor;
        this.inactiveTrackColor = inactiveColor;
        invalidate();
    }

    public void setOnCheckedChangeListener(OnCheckedChangeListener l) {
        this.listener = l;
    }

    public boolean isChecked() {
        return checked;
    }

    public void setChecked(boolean value, boolean animate) {
        this.checked = value;
        float target = value ? 1f : 0f;
        if (animator != null) {
            animator.cancel();
        }
        if (!animate) {
            animProgress = target;
            invalidate();
            return;
        }
        animator = ValueAnimator.ofFloat(animProgress, target);
        animator.setDuration(210);
        animator.setInterpolator(new DecelerateInterpolator());
        animator.addUpdateListener(a -> {
            animProgress = (float) a.getAnimatedValue();
            invalidate();
        });
        animator.start();
    }

    private int dp(int v) {
        return (int) TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP, v, getResources().getDisplayMetrics()
        );
    }

    @Override
    protected void onMeasure(int widthMeasureSpec, int heightMeasureSpec) {
        setMeasuredDimension(dp(48), dp(28));
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        float w = getWidth();
        float h = getHeight();
        float radius = h * 0.5f;

        int trackCol = (int) argbEvaluator.evaluate(animProgress, inactiveTrackColor, activeTrackColor);
        trackPaint.setColor(trackCol);
        trackRect.set(0f, 0f, w, h);
        canvas.drawRoundRect(trackRect, radius, radius, trackPaint);

        float pad = dp(3);
        float thumbR = radius - pad;
        float minCx = radius;
        float maxCx = w - radius;
        // Support RTL direction visually too!
        float effectiveT = getLayoutDirection() == LAYOUT_DIRECTION_RTL ? (1f - animProgress) : animProgress;
        float cx = minCx + (maxCx - minCx) * effectiveT;
        float cy = radius;

        canvas.drawCircle(cx, cy + dp(1), thumbR, shadowPaint);
        canvas.drawCircle(cx, cy, thumbR, thumbPaint);
    }
}
