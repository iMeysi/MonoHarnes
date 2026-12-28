package com.monoai.rust;

import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.util.TypedValue;
import android.view.View;
import android.view.animation.DecelerateInterpolator;
import android.view.animation.LinearInterpolator;

public class AuraRingView extends View {

    private float progress = 0.88f;
    private float animatedProgress = 0.0f;
    private boolean spinning = false;
    private float spinAngle = 0f;
    private String primaryLabel = "92%";
    private String subLabel = "Flow";

    private int trackColor = Color.parseColor("#E5E9F2");
    private int arcColor = Color.parseColor("#121620");
    private int spinColor = Color.parseColor("#4F67FF");
    private int primaryTextColor = Color.parseColor("#121620");
    private int subTextColor = Color.parseColor("#9299A6");

    private final Paint trackPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint arcPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint bigTextPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint subTextPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final RectF oval = new RectF();

    private ValueAnimator sweepAnimator;
    private ValueAnimator spinAnimator;

    public AuraRingView(Context context) {
        super(context);
        trackPaint.setStyle(Paint.Style.STROKE);
        trackPaint.setStrokeCap(Paint.Cap.ROUND);
        arcPaint.setStyle(Paint.Style.STROKE);
        arcPaint.setStrokeCap(Paint.Cap.ROUND);

        bigTextPaint.setTextAlign(Paint.Align.CENTER);
        bigTextPaint.setTypeface(Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD));
        subTextPaint.setTextAlign(Paint.Align.CENTER);
    }

    private float dp(float v) {
        return TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP, v, getResources().getDisplayMetrics()
        );
    }

    public void setColors(int track, int arc, int spin, int primaryText, int subText) {
        this.trackColor = track;
        this.arcColor = arc;
        this.spinColor = spin;
        this.primaryTextColor = primaryText;
        this.subTextColor = subText;
        invalidate();
    }

    public void setGauge(float targetProgress, String primary, String sub) {
        this.progress = Math.max(0.05f, Math.min(1f, targetProgress));
        this.primaryLabel = primary != null ? primary : "";
        this.subLabel = sub != null ? sub : "";
        if (sweepAnimator != null) sweepAnimator.cancel();
        sweepAnimator = ValueAnimator.ofFloat(animatedProgress, this.progress);
        sweepAnimator.setDuration(620);
        sweepAnimator.setInterpolator(new DecelerateInterpolator());
        sweepAnimator.addUpdateListener(a -> {
            animatedProgress = (float) a.getAnimatedValue();
            invalidate();
        });
        sweepAnimator.start();
    }

    public void setSpinning(boolean active) {
        if (this.spinning == active) return;
        this.spinning = active;
        if (spinAnimator != null) {
            spinAnimator.cancel();
            spinAnimator = null;
        }
        if (active) {
            spinAnimator = ValueAnimator.ofFloat(0f, 360f);
            spinAnimator.setDuration(1300);
            spinAnimator.setRepeatCount(ValueAnimator.INFINITE);
            spinAnimator.setInterpolator(new LinearInterpolator());
            spinAnimator.addUpdateListener(a -> {
                spinAngle = (float) a.getAnimatedValue();
                invalidate();
            });
            spinAnimator.start();
        }
        invalidate();
    }

    @Override
    protected void onDetachedFromWindow() {
        if (sweepAnimator != null) sweepAnimator.cancel();
        if (spinAnimator != null) spinAnimator.cancel();
        super.onDetachedFromWindow();
    }

    @Override
    protected void onMeasure(int widthMeasureSpec, int heightMeasureSpec) {
        int s = (int) dp(138);
        setMeasuredDimension(s, s);
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        float size = Math.min(getWidth(), getHeight());
        float stroke = dp(10);
        float pad = stroke * 0.65f;
        oval.set(pad, pad, size - pad, size - pad);

        trackPaint.setStrokeWidth(stroke);
        trackPaint.setColor(trackColor);
        canvas.drawOval(oval, trackPaint);

        arcPaint.setStrokeWidth(stroke);
        arcPaint.setColor(spinning ? spinColor : arcColor);
        if (spinning) {
            canvas.drawArc(oval, -90f + spinAngle, 130f, false, arcPaint);
        } else {
            canvas.drawArc(oval, -90f, 360f * animatedProgress, false, arcPaint);
        }

        float cx = size * 0.5f;
        float cy = size * 0.5f;
        bigTextPaint.setColor(primaryTextColor);
        bigTextPaint.setTextSize(dp(24));
        canvas.drawText(primaryLabel, cx, cy + dp(2), bigTextPaint);

        subTextPaint.setColor(subTextColor);
        subTextPaint.setTextSize(dp(12));
        canvas.drawText(subLabel, cx, cy + dp(21), subTextPaint);
    }
}
