package com.monoai.rust;

import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.RectF;
import android.util.TypedValue;
import android.view.View;
import android.view.animation.LinearInterpolator;

public class AuraRingView extends View {

    private boolean spinning = false;
    private float spinAngle = 0f;
    private int trackColor = Color.parseColor("#24242B");
    private int arcColor = Color.parseColor("#E4E4E7");
    private final Paint trackPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint arcPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final RectF oval = new RectF();
    private ValueAnimator spinAnimator;

    public AuraRingView(Context context) {
        super(context);
        trackPaint.setStyle(Paint.Style.STROKE);
        trackPaint.setStrokeCap(Paint.Cap.ROUND);
        arcPaint.setStyle(Paint.Style.STROKE);
        arcPaint.setStrokeCap(Paint.Cap.ROUND);
    }

    private float dp(float v) {
        return TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP, v, getResources().getDisplayMetrics()
        );
    }

    public void setColors(int track, int arc) {
        this.trackColor = track;
        this.arcColor = arc;
        invalidate();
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
            spinAnimator.setDuration(1100);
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
        if (spinAnimator != null) spinAnimator.cancel();
        super.onDetachedFromWindow();
    }

    @Override
    protected void onMeasure(int widthMeasureSpec, int heightMeasureSpec) {
        int s = (int) dp(24);
        setMeasuredDimension(s, s);
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        float size = Math.min(getWidth(), getHeight());
        float stroke = dp(2.4f);
        float pad = stroke;
        oval.set(pad, pad, size - pad, size - pad);
        trackPaint.setStrokeWidth(stroke);
        trackPaint.setColor(trackColor);
        canvas.drawOval(oval, trackPaint);
        arcPaint.setStrokeWidth(stroke);
        arcPaint.setColor(arcColor);
        canvas.drawArc(oval, -90f + spinAngle, 110f, false, arcPaint);
    }
}
