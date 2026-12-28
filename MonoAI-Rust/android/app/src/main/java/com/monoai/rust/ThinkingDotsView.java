package com.monoai.rust;

import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.util.TypedValue;
import android.view.View;
import android.view.animation.LinearInterpolator;

public class ThinkingDotsView extends View {

    private final Paint dotPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private int dotColor = Color.parseColor("#ECECEF");
    private float phase = 0f;
    private ValueAnimator animator;

    public ThinkingDotsView(Context context) {
        super(context);
        dotPaint.setStyle(Paint.Style.FILL);
    }

    public void setDotColor(int color) {
        this.dotColor = color;
        invalidate();
    }

    private float dp(float v) {
        return TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP, v, getResources().getDisplayMetrics()
        );
    }

    @Override
    protected void onAttachedToWindow() {
        super.onAttachedToWindow();
        startAnim();
    }

    @Override
    protected void onDetachedFromWindow() {
        if (animator != null) {
            animator.cancel();
            animator = null;
        }
        super.onDetachedFromWindow();
    }

    private void startAnim() {
        if (animator != null) animator.cancel();
        animator = ValueAnimator.ofFloat(0f, (float) (Math.PI * 2.0));
        animator.setDuration(1150);
        animator.setRepeatCount(ValueAnimator.INFINITE);
        animator.setInterpolator(new LinearInterpolator());
        animator.addUpdateListener(a -> {
            phase = (float) a.getAnimatedValue();
            invalidate();
        });
        animator.start();
    }

    @Override
    protected void onMeasure(int widthMeasureSpec, int heightMeasureSpec) {
        setMeasuredDimension((int) dp(36), (int) dp(20));
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        float cyBase = getHeight() * 0.60f;
        float baseR = dp(2.3f);
        float maxLift = dp(4.8f);
        int red = Color.red(dotColor);
        int green = Color.green(dotColor);
        int blue = Color.blue(dotColor);

        for (int i = 0; i < 3; i++) {
            double s = Math.sin(phase - i * 0.78) * 0.5 + 0.5;
            double eased = Math.pow(s, 1.85);
            float lift = (float) eased * maxLift;
            float r = baseR + (float) eased * dp(0.95f);
            int alpha = (int) (90 + eased * 165);
            dotPaint.setColor(Color.argb(alpha, red, green, blue));
            float cx = dp(7) + i * dp(11);
            canvas.drawCircle(cx, cyBase - lift, r, dotPaint);
        }
    }
}
