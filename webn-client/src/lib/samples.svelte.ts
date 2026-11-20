
// AI-generated code samples just for preview
export const codeSamples = $state([
    `function calculateTotal(items) {
    let total = 0;
    for (const item of items) {
      if (item.price > 0) {
        total += item.price * (item.quantity || 1);
      }
    }
    return total;
    }`,

    `const fetchUserData = async (userId) => {
      try {
        const response = await fetch(\`https://example.com\${userId}\`);
        if (!response.ok) throw new Error('Network error');
        const data = await response.json();
        return data.profile;
      } catch (err) {
        console.error('Failed to load user:', err);
      }
    };`,

    `constructor(x, y) {
        this.x = x;
        this.y = y;
      }
      distanceFromOrigin() {
      return Math.sqrt(this.x ** 2 + this.y ** 2);
    }`,

    `class Point {
    }`,

    `const debounce = (func, delay) => {
      let timeoutId;
      return (...args) => {
        clearTimeout(timeoutId);
        timeoutId = setTimeout(() => {
          func.apply(this, args);
        }, delay);
      };
    };`,

    `const activeUsers = users
    .filter(user => user.isActive && user.age >= 18)
    .map(user => ({
      id: user.id,
      fullName: \`\${user.firstName} \${user.lastName}\`
    }))
    .sort((a, b) => a.fullName.localeCompare(b.fullName));`,

    `const express = require('express');
      const app = express();
      app.use(express.json());

      app.get('/api/health', (req, res) => {
        res.status(200).json({ status: 'OK', timestamp: Date.now() });
    });`,

    `const useLocalStorage = (key, initialValue) => {
      const stored = localStorage.getItem(key);
      const value = stored ? JSON.parse(stored) : initialValue;
      
      const setValue = (newValue) => {
        localStorage.setItem(key, JSON.stringify(newValue));
      };
      return [value, setValue];
    };`,

    `const uniqueElements = (array1, array2) => {
      const combined = [...array1, ...array2];
      const uniqueSet = new Set(combined);
      return Array.from(uniqueSet);
    };`,

    `const validateEmail = (email) => {
      const re = /^[^\\s@]+@[^\\s@]+\\.[^\\s@]+$/;
      if (!email) return false;
      return re.test(String(email).toLowerCase());
    };`,

    `const observer = new IntersectionObserver((entries) => {
      entries.forEach(entry => {
        if (entry.isIntersecting) {
          entry.target.classList.add('visible');
          observer.unobserve(entry.target);
        }
      });
    }, { threshold: 0.1 });`,
  ]);
