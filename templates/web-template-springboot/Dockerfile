# =============================================================================
# Spring Boot — dev (spring-boot:run + devtools) and prod (layered jar) from
# the shared lds/java-dev build image.
# =============================================================================
FROM lds/java-dev:25 AS build
WORKDIR /app
COPY pom.xml .
RUN mvn -q -B dependency:go-offline || true
COPY src ./src
RUN mvn -q -B clean package -DskipTests

FROM lds/java-dev:25 AS dev
WORKDIR /app
COPY pom.xml .
RUN mvn -q -B dependency:go-offline || true
COPY src ./src
EXPOSE 8080
CMD ["mvn", "-q", "-B", "spring-boot:run"]

FROM eclipse-temurin:21-jre-alpine AS prod
WORKDIR /app
COPY --from=build /app/target/*.jar /app/app.jar
ENV JAVA_OPTS=""
EXPOSE 8080
CMD ["sh", "-c", "java $JAVA_OPTS -jar /app/app.jar"]