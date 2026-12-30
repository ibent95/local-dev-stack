package com.example.vaadin;

import com.vaadin.flow.component.Text;
import com.vaadin.flow.component.html.Anchor;
import com.vaadin.flow.component.html.Article;
import com.vaadin.flow.component.html.Code;
import com.vaadin.flow.component.html.Div;
import com.vaadin.flow.component.html.Footer;
import com.vaadin.flow.component.html.H1;
import com.vaadin.flow.component.html.H2;
import com.vaadin.flow.component.html.Header;
import com.vaadin.flow.component.html.Input;
import com.vaadin.flow.component.html.Main;
import com.vaadin.flow.component.html.NativeButton;
import com.vaadin.flow.component.html.NativeForm;
import com.vaadin.flow.component.html.NativeLabel;
import com.vaadin.flow.component.html.Paragraph;
import com.vaadin.flow.component.html.Section;
import com.vaadin.flow.component.html.Span;
import com.vaadin.flow.router.BeforeEnterEvent;
import com.vaadin.flow.router.BeforeEnterObserver;
import com.vaadin.flow.router.PageTitle;
import com.vaadin.flow.router.Route;
import com.vaadin.flow.server.VaadinResponse;
import com.vaadin.flow.server.VaadinService;

import java.net.InetAddress;
import java.net.UnknownHostException;
import java.util.List;
import java.util.Map;

// Server-side Flow view rendered at the root path. The page mirrors the shared
// web-template-rust design with server-rendered Java components instead of a
// template engine.
@Route("")
@PageTitle("web-template-vaadin · web starter")
public class MainView extends Div implements BeforeEnterObserver {

    private String name = "";
    private String error = null;

    @Override
    public void beforeEnter(BeforeEnterEvent event) {
        name = "";
        error = null;

        Map<String, List<String>> parameters = event.getLocation()
                .getQueryParameters()
                .getParameters();
        List<String> values = parameters.getOrDefault("name", List.of());
        if (values.size() > 1) {
            error = "Please provide a single name.";
        } else if (values.size() == 1 && !values.get(0).isBlank()) {
            try {
                name = NameValidator.validate(values.get(0));
            } catch (IllegalArgumentException ex) {
                error = ex.getMessage();
            }
        }
        if (error != null) {
            VaadinResponse response = VaadinService.getCurrentResponse();
            if (response != null) {
                response.setStatus(400);
            }
        }
        renderPage();
    }

    private void renderPage() {
        removeAll();

        Anchor skip = new Anchor("#main", "Skip to content");
        skip.setRouterIgnore(true);
        skip.addClassName("skip-link");

        Header header = new Header();
        header.addClassName("site-header");
        Div headerInner = new Div();
        headerInner.addClassNames("shell", "header-inner");

        Anchor brand = new Anchor();
        brand.setHref("/");
        brand.setRouterIgnore(true);
        brand.addClassName("brand");
        Span brandMark = new Span("V");
        brandMark.addClassName("brand-mark");
        brandMark.getElement().setAttribute("aria-hidden", "true");
        Span brandName = new Span("web-template-vaadin");
        brandName.addClassName("brand-name");
        brand.add(brandMark, brandName);

        NativeButton themeToggle = new NativeButton();
        themeToggle.setType(NativeButton.Type.BUTTON);
        themeToggle.addClassName("theme-toggle");
        themeToggle.getElement().setAttribute("data-theme-toggle", "");
        themeToggle.getElement().setAttribute("aria-label", "Switch theme");
        Span themeIcon = new Span("◐");
        themeIcon.addClassName("theme-toggle__icon");
        themeIcon.getElement().setAttribute("data-theme-icon", "");
        themeIcon.getElement().setAttribute("aria-hidden", "true");
        Span themeLabel = new Span("Theme");
        themeLabel.addClassName("theme-toggle__label");
        themeLabel.getElement().setAttribute("data-theme-label", "");
        themeToggle.add(themeIcon, themeLabel);

        headerInner.add(brand, themeToggle);
        header.add(headerInner);

        Main main = new Main();
        main.setId("main");
        main.addClassName("shell");

        main.add(buildHero());
        main.add(buildController());
        main.add(buildCards());

        Footer footer = new Footer();
        footer.addClassName("site-footer");
        Div footerInner = new Div();
        footerInner.addClassNames("shell", "footer-inner");
        Paragraph served = new Paragraph();
        served.add("Served by ");
        served.add(new Code(hostname()));
        Paragraph links = new Paragraph();
        Anchor healthLink = new Anchor("/health", "/health");
        healthLink.setRouterIgnore(true);
        links.add(healthLink, new Text(" · Vaadin Flow"));
        footerInner.add(served, links);
        footer.add(footerInner);

        add(skip, header, main, footer);
    }

    private Section buildHero() {
        Section hero = new Section();
        hero.addClassName("hero");
        hero.getElement().setAttribute("aria-labelledby", "hero-title");

        Paragraph eyebrow = new Paragraph("Vaadin Flow · Spring Boot · Java");
        eyebrow.addClassName("eyebrow");

        H1 title = new H1();
        title.setId("hero-title");
        Span accent = new Span(name.isEmpty() ? "world" : name);
        accent.addClassName("accent");
        title.add(new Text("Hello, "), accent, new Text("."));

        Paragraph lede = new Paragraph();
        lede.addClassName("lede");
        lede.add("A deliberately small Vaadin starter: this page is built with server-side Flow components in Java, ");
        lede.add("styled by one external stylesheet served from ");
        lede.add(new Code("/static"));
        lede.add(", and finished with a little vanilla JavaScript.");

        Div actions = new Div();
        actions.addClassName("hero-actions");
        Anchor tryButton = new Anchor("#controller", "Try the controller");
        tryButton.setRouterIgnore(true);
        tryButton.addClassName("button");
        Anchor healthButton = new Anchor("/health", "Health check");
        healthButton.addClassNames("button", "button--ghost");
        healthButton.setRouterIgnore(true);
        actions.add(tryButton, healthButton);

        hero.add(eyebrow, title, lede, actions);
        return hero;
    }

    private Section buildController() {
        Section panel = new Section();
        panel.setId("controller");
        panel.addClassName("panel");
        panel.getElement().setAttribute("aria-labelledby", "controller-title");

        Div head = new Div();
        head.addClassName("panel-head");
        Div titleBlock = new Div();
        Paragraph eyebrow = new Paragraph("Backend");
        eyebrow.addClassName("eyebrow");
        H2 title = new H2("A controller round trip");
        title.setId("controller-title");
        titleBlock.add(eyebrow, title);
        Code pill = new Code("POST /greet");
        pill.addClassName("pill");
        head.add(titleBlock, pill);

        Paragraph copy = new Paragraph();
        copy.addClassName("panel-copy");
        copy.add("Submit a name. A native HTML form posts it to ");
        copy.add(new Code("POST /greet"));
        copy.add(", Spring MVC validates it and redirects back to this Flow view with the query string (Post/Redirect/Get), so a refresh is safe. Nothing is stored.");

        NativeForm form = new NativeForm();
        form.setAction("/greet");
        form.setMethod(NativeForm.Method.POST);
        form.addClassName("greet-form");

        Div field = new Div();
        field.addClassName("field");

        NativeLabel label = new NativeLabel();
        label.add("Your name");
        Span hint = new Span("max 60");
        hint.addClassName("hint");
        hint.getElement().setAttribute("data-name-hint", "");
        label.add(hint);
        label.setFor("name");

        Div row = new Div();
        row.addClassName("field-row");
        Input input = new Input();
        input.setId("name");
        input.setName("name");
        input.setType("text");
        input.setValue(name);
        input.setPlaceholder("Ada Lovelace");
        input.setAutocomplete("name");
        input.getElement().setAttribute("maxlength", String.valueOf(NameValidator.MAX_NAME_LENGTH));
        input.getElement().setAttribute("required", true);
        NativeButton submit = new NativeButton("Say hello");
        submit.setType(NativeButton.Type.SUBMIT);
        submit.addClassName("button");
        row.add(input, submit);

        field.add(label, row);
        form.add(field);
        panel.add(head, copy, form);

        if (!name.isEmpty()) {
            Paragraph result = new Paragraph();
            result.addClassName("result");
            result.getElement().setAttribute("role", "status");
            Span strongName = new Span(name);
            strongName.addClassName("result-name");
            result.add(new Text("The Flow view received "), strongName,
                    new Text(" and redirected back here with the query string, so a refresh repeats it safely."));
            panel.add(result);
        }
        if (error != null) {
            Paragraph alert = new Paragraph(error);
            alert.addClassNames("result", "result--error");
            alert.getElement().setAttribute("role", "alert");
            panel.add(alert);
        }
        return panel;
    }

    private Section buildCards() {
        Section grid = new Section();
        grid.addClassName("grid");
        grid.getElement().setAttribute("aria-label", "What this baseline demonstrates");

        grid.add(card("{ }", "Controller", "MainView.java builds the page with Flow HTML components; GreetController.java maps /health and the native POST /greet."));
        grid.add(card("#", "CSS", "META-INF/resources/static/css/style.css is served at /static/css/style.css; the same layout as web-template-rust with Vaadin colors."));
        grid.add(card("JS", "Vanilla JS", "A persisted theme toggle and a live character counter: progressive enhancement layered over the Flow UI with no bundler."));
        return grid;
    }

    private Article card(String icon, String title, String text) {
        Article article = new Article();
        article.addClassName("card");
        Span badge = new Span(icon);
        badge.addClassName("card-icon");
        badge.getElement().setAttribute("aria-hidden", "true");
        H2 heading = new H2(title);
        Paragraph copy = new Paragraph(text);
        article.add(badge, heading, copy);
        return article;
    }

    private static String hostname() {
        try {
            return InetAddress.getLocalHost().getHostName();
        } catch (UnknownHostException ignored) {
            return "unknown";
        }
    }
}
