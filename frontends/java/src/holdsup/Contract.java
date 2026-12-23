package holdsup;

import java.lang.annotation.*;

/** Marks a static method in a file named {@code SomethingProof.java} that says what some code must do. Its parameters are the inputs. */
@Retention(RetentionPolicy.RUNTIME)
@Target(ElementType.METHOD)
public @interface Contract {
  /** How many times to follow each loop. */
  int unroll() default 16;
  /** The time limit for the proof. */
  int seconds() default 60;
}
