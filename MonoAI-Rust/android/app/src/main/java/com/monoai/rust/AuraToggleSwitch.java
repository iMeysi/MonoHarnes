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
import android.view.animation.PathInterpolator;

public class AuraToggleSwitch extends View {

    public interface OnCheckedChangeListener {
        void onCheckedChanged(boolean checked);
    }

    private boolean checked = false;
    private float animProgress = 0f;
    private int activeTrackColor = Color.parseColor("#E4E4E7");
    private int inactiveTrackColor = Color.parseColor("#2A2A32");
    private int activeThumbColor = Color.parseColor("#09090B");
    private int inactiveThumbColor = Color.parseColor("#A1A1AA");
    private final Paint trackPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint strokePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint thumbPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final RectF trackRect = new RectF();
    private final RectF thumbRect = new RectF();
    private final ArgbEvaluator argbEvaluator = new ArgbEvaluator();
    private ValueAnimator animator;
    private OnCheckedChangeListener listener;

    public AuraToggleSwitch(Context context) {
        super(context);
        strokePaint.setStyle(Paint.Style.STROKE);
        strokePaint.setStrokeWidth(dp(1));
        strokePaint.setColor(Color.argb(30, 255, 255, 255));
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

    public void setThumbColors(int activeThumb, int inactiveThumb) {
        this.activeThumbColor = activeThumb;
        this.inactiveThumbColor = inactiveThumb;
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
        animator.setDuration(230);
        animator.setInterpolator(new PathInterpolator(0.22f, 1f, 0.36f, 1f));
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
        setMeasuredDimension(dp(46), dp(26));
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        float w = getWidth();
        float h = getHeight();
        float radius = h * 0.5f;

        int trackCol = (int) argbEvaluator.evaluate(animProgress, inactiveTrackColor, activeTrackColor);
        trackPaint.setColor(trackCol);
        trackRect.set(0.5f, 0.5f, w - 0.5f, h - 0.5f);
        canvas.drawRoundRect(trackRect, radius, radius, trackPaint);
        canvas.drawRoundRect(trackRect, radius, radius, strokePaint);

        int thumbCol = (int) argbEvaluator.evaluate(animProgress, inactiveThumbColor, activeThumbColor);
        thumbPaint.setColor(thumbCol);
        float pad = dp(3);
        float thumbR = radius - pad;
        // Subtle organic pill stretch mid-transition (peaks at animProgress = 0.5)
        float midStretch = (float) Math.sin(animProgress * Math.PI) * dp(2);
        float effectiveT = getLayoutDirection() == LAYOUT_DIRECTION_RTL ? (1f - animProgress) : animProgress;
        float cx = radius + (w - 2f * radius) * effectiveT;
        thumbRect.set(cx - thumbR - midStretch, radius - thumbR, cx + thumbR + midStretch, radius + thumbR);
        canvas.drawRoundRect(thumbRect, thumbR, thumbR, thumbPaint);
    }
}
