package holdsup;

import java.lang.annotation.*;

/** The length of an array. A proof says nothing about longer ones. */
@Retention(RetentionPolicy.RUNTIME)
@Target(ElementType.PARAMETER)
public @interface Size {
  int min() default 0;
  int max();
}
